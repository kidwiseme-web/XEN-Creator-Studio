#include <sherpa-onnx/c-api/c-api.h>
#ifdef XEN_EXTERNAL_PHONEMIZER
#include <piper-phonemize/c-api.h>
#endif
#define NOMINMAX
#include <windows.h>
#include <psapi.h>

#include <algorithm>
#include <chrono>
#include <cmath>
#include <filesystem>
#include <fstream>
#include <iostream>
#include <memory>
#include <stdexcept>
#include <string>
#include <vector>

namespace {
using Clock = std::chrono::steady_clock;
namespace fs = std::filesystem;

double elapsed(Clock::time_point start) {
    return std::chrono::duration<double, std::milli>(Clock::now() - start).count();
}

std::vector<std::string> read_script(const fs::path& path) {
    constexpr unsigned max_bytes = 32000;
    if (fs::file_size(path) > max_bytes) throw std::runtime_error("Script exceeds limit");
    std::ifstream in(path, std::ios::binary);
    std::string text((std::istreambuf_iterator<char>(in)), {});
    if (text.empty() || text.size() > max_bytes
        || text.find('\0') != std::string::npos || text.find('\r') != std::string::npos
        || !MultiByteToWideChar(CP_UTF8, MB_ERR_INVALID_CHARS, text.data(),
                               static_cast<int>(text.size()), nullptr, 0)) {
        throw std::runtime_error("Expected bounded UTF-8 text with LF line endings");
    }
    std::vector<std::string> segments;
    for (size_t start = 0; start < text.size();) {
        size_t end = text.find("\n\n", start);
        auto paragraph = text.substr(start, end - start);
        if (!paragraph.empty()) segments.push_back(std::move(paragraph));
        if (end == std::string::npos) break;
        start = end + 2;
    }
    if (segments.empty() || segments.size() > 64
        || std::any_of(segments.begin(), segments.end(), [](const auto& s) { return s.size() > 1200; })) {
        throw std::runtime_error("Invalid segment count or size");
    }
    return segments;
}

struct Progress {
    Clock::time_point start;
    double first_audio_ms = -1;
};

int measured_audio(const float*, int32_t count, float, void* context) {
    auto& progress = *static_cast<Progress*>(context);
    if (count > 0 && progress.first_audio_ms < 0) {
        progress.first_audio_ms = elapsed(progress.start);
    }
    return 1;
}

double cpu_seconds() {
    FILETIME created, exited, kernel, user;
    if (!GetProcessTimes(GetCurrentProcess(), &created, &exited, &kernel, &user)) {
        throw std::runtime_error("Process CPU timing unavailable");
    }
    auto ticks = [](FILETIME value) {
        return (static_cast<uint64_t>(value.dwHighDateTime) << 32) | value.dwLowDateTime;
    };
    return (ticks(kernel) + ticks(user)) / 1e7;
}

int run(int argc, wchar_t** argv) {
    if (argc != 7) throw std::runtime_error("Expected engine, model directory, script, output directory, trials, and rate");
    const fs::path model = argv[2];
    const auto paragraphs = read_script(argv[3]);
    const fs::path output = argv[4];
    const auto trials = std::stoi(argv[5]);
    const auto speed = std::stof(argv[6]);
    if (trials < 1 || trials > 8 || !std::isfinite(speed) || speed < .75f || speed > 1.25f) {
        throw std::runtime_error("Invalid trial count or rate");
    }
    if (!fs::create_directory(output)) throw std::runtime_error("Output directory already exists");
    const bool kokoro = std::wstring(argv[1]) == L"kokoro";
    if (!kokoro && std::wstring(argv[1]) != L"piper") throw std::runtime_error("Unknown engine");
    const auto weights = (model / (kokoro ? "model.onnx" : "en_US-ljspeech-medium.onnx")).string();
    const auto voices = (model / "voices.bin").string();
    const auto tokens = (model / "tokens.txt").string();
    const auto phonemes = (model / "espeak-ng-data").string();
    const auto lexicon = (model / "lexicon-us-en.txt").string();
    SherpaOnnxOfflineTtsConfig config{};
    config.model.num_threads = 1;
    config.model.provider = "cpu";
    config.max_num_sentences = 1;
    if (kokoro) {
        auto& entry = config.model.kokoro;
        entry.model = weights.c_str();
        entry.voices = voices.c_str();
        entry.tokens = tokens.c_str();
        entry.length_scale = 1;
#ifndef XEN_EXTERNAL_PHONEMIZER
        entry.data_dir = phonemes.c_str();
        if (fs::exists(lexicon)) entry.lexicon = lexicon.c_str();
#endif
    } else {
        auto& entry = config.model.vits;
        entry.model = weights.c_str();
        entry.tokens = tokens.c_str();
#ifndef XEN_EXTERNAL_PHONEMIZER
        entry.data_dir = phonemes.c_str();
#endif
        entry.noise_scale = 0.667f;
        entry.noise_scale_w = 0.8f;
        entry.length_scale = 1;
    }
    const auto init = Clock::now();
#ifdef XEN_EXTERNAL_PHONEMIZER
    if (PiperPhonemizeInitialize(phonemes.c_str()) <= 0) {
        throw std::runtime_error("External phonemizer initialization failed");
    }
#endif
    const std::unique_ptr<const SherpaOnnxOfflineTts, decltype(&SherpaOnnxDestroyOfflineTts)> tts(
        SherpaOnnxCreateOfflineTts(&config), SherpaOnnxDestroyOfflineTts);
    if (!tts) throw std::runtime_error("Model initialization failed");
    const double init_ms = elapsed(init);
    const int rate = SherpaOnnxOfflineTtsSampleRate(tts.get());
    const int sid = kokoro ? 3 : 0;
    if (rate < 8000 || rate > 48000 || SherpaOnnxOfflineTtsNumSpeakers(tts.get()) <= sid) {
        throw std::runtime_error("Unexpected model rate or speaker table");
    }
    const size_t limit = static_cast<size_t>(rate) * 900;
    std::cout << "XEN-VOICE generation-ready" << std::endl;
    for (int trial = 0; trial < trials; ++trial) {
        Progress progress{Clock::now()};
        const auto cpu_start = cpu_seconds();
        std::vector<float> samples;
        size_t clipping = 0;
        double peak = 0;
        std::vector<size_t> segment_ends;
        for (const auto& paragraph : paragraphs) {
            SherpaOnnxGenerationConfig generation{};
            generation.sid = sid;
            generation.speed = speed;
#ifdef XEN_EXTERNAL_PHONEMIZER
            const std::unique_ptr<PiperPhonemizeResult, decltype(&PiperPhonemizeDestroyResult)> pronunciation(
                PiperPhonemizeText(paragraph.c_str(), "en-us"), PiperPhonemizeDestroyResult);
            if (!pronunciation) throw std::runtime_error("Phonemization failed");
            const int32_t sentence_count = PiperPhonemizeResultGetNumSentences(pronunciation.get());
            if (sentence_count < 1 || sentence_count > 120) {
                throw std::runtime_error("Invalid phoneme sentence count");
            }
            std::vector<int32_t> codepoints;
            std::vector<int32_t> lengths;
            for (int32_t sentence = 0; sentence < sentence_count; ++sentence) {
                const int32_t size = PiperPhonemizeResultGetNumPhonemes(pronunciation.get(), sentence);
                if (size == 0) continue;
                const int32_t* data = PiperPhonemizeResultGetPhonemes(pronunciation.get(), sentence);
                if (!data || size < 1 || size > 4096) {
                    throw std::runtime_error("Invalid phoneme sequence");
                }
                codepoints.insert(codepoints.end(), data, data + size);
                lengths.push_back(size);
            }
            if (lengths.empty()) throw std::runtime_error("Segment contains no pronounceable text");
            generation.phoneme_codepoints = codepoints.data();
            generation.phoneme_codepoints_lens = lengths.data();
            generation.phoneme_codepoints_num_sentences = static_cast<int32_t>(lengths.size());
#endif
            const std::unique_ptr<const SherpaOnnxGeneratedAudio,
                                  decltype(&SherpaOnnxDestroyOfflineTtsGeneratedAudio)> audio(
                SherpaOnnxOfflineTtsGenerateWithConfig(tts.get(), paragraph.c_str(), &generation,
                                                       measured_audio, &progress),
                SherpaOnnxDestroyOfflineTtsGeneratedAudio);
            if (!audio || !audio->samples || audio->n <= 0 || audio->sample_rate != rate
                || static_cast<size_t>(audio->n) > limit - samples.size()) {
                throw std::runtime_error("Missing or invalid generated segment");
            }
            for (int i = 0; i < audio->n; ++i) {
                const float value = audio->samples[i];
                if (!std::isfinite(value)) throw std::runtime_error("Non-finite generated sample");
                peak = std::max(peak, static_cast<double>(std::abs(value)));
                clipping += std::abs(value) >= 1;
                samples.push_back(value);
            }
            segment_ends.push_back(samples.size());
        }
        const auto synth_ms = elapsed(progress.start);
        const auto cpu = cpu_seconds() - cpu_start;
        const auto write = Clock::now();
        const auto wav = (output / (std::to_string(trial + 1) + ".wav")).string();
        if (!SherpaOnnxWriteWave(samples.data(), static_cast<int32_t>(samples.size()), rate, wav.c_str())) {
            throw std::runtime_error("Could not write WAV");
        }
        const auto write_ms = elapsed(write);
        PROCESS_MEMORY_COUNTERS_EX memory{};
        memory.cb = sizeof(memory);
        if (!GetProcessMemoryInfo(GetCurrentProcess(), reinterpret_cast<PROCESS_MEMORY_COUNTERS*>(&memory),
                                  sizeof(memory))) {
            throw std::runtime_error("Process memory timing unavailable");
        }
        const double duration = static_cast<double>(samples.size()) / rate;
        std::cout << "{\"trial\":" << trial + 1 << ",\"init_ms\":" << init_ms
                  << ",\"first_audio_ms\":" << progress.first_audio_ms << ",\"synth_ms\":" << synth_ms
                  << ",\"write_ms\":" << write_ms << ",\"rate\":" << rate << ",\"samples\":"
                  << samples.size() << ",\"seconds\":" << duration << ",\"rtf\":"
                  << synth_ms / (1000 * duration) << ",\"peak_working_set_bytes\":" << memory.PeakWorkingSetSize
                  << ",\"private_bytes_at_write\":" << memory.PrivateUsage << ",\"cpu_seconds\":" << cpu
                  << ",\"float_peak\":" << peak << ",\"clipped_samples\":" << clipping << ",\"segment_ends\":[";
        for (size_t i = 0; i < segment_ends.size(); ++i) {
            if (i) std::cout << ',';
            std::cout << segment_ends[i];
        }
        std::cout << "]}" << std::endl;
    }
    return 0;
}
}

int wmain(int argc, wchar_t** argv) {
    try {
        return run(argc, argv);
    } catch (const std::exception& error) {
        std::cerr << error.what() << '\n';
        return 1;
    }
}
