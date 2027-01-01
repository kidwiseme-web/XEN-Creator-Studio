import { type RefObject, useEffect, useState } from "react";

export type SafePlatform = "generic" | "youtube" | "shorts" | "tiktok" | "reels" | "snapchat" | "x" | "linkedin";

export const safePlatforms: { id: SafePlatform; label: string }[] = [
  { id: "generic", label: "Generic safe area" },
  { id: "shorts", label: "YouTube Shorts" },
  { id: "tiktok", label: "TikTok" },
  { id: "reels", label: "Instagram Reels" },
  { id: "snapchat", label: "Snapchat" },
  { id: "youtube", label: "YouTube" },
  { id: "x", label: "X" },
  { id: "linkedin", label: "LinkedIn" },
];

export function SafeAreaGuide({ video, platform = "generic" }: { video: RefObject<HTMLVideoElement | null>; platform?: SafePlatform }) {
  const [size, setSize] = useState<{ width: number; height: number }>();

  useEffect(() => {
    const player = video.current;
    if (!player) return;

    function measure() {
      if (!player || !player.videoWidth || !player.videoHeight) return;
      const scale = Math.min(player.clientWidth / player.videoWidth, player.clientHeight / player.videoHeight);
      setSize({ width: player.videoWidth * scale, height: player.videoHeight * scale });
    }

    const observer = new ResizeObserver(measure);
    observer.observe(player);
    player.addEventListener("resize", measure);
    measure();
    return () => {
      observer.disconnect();
      player.removeEventListener("resize", measure);
    };
  }, [video]);

  if (!size) return null;
  return <div className={"studio-safe-area p-" + platform} style={size} aria-hidden="true">
    <div className="studio-safe-action" />
    <div className="studio-safe-title" />
  </div>;
}
