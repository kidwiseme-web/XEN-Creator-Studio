# How to export a cookies.txt file

Some videos need a signed-in session. An example is an age-restricted Facebook reel.
For these videos, XEN needs a `cookies.txt` file that holds the sign-in cookies of
your normal browser.

You make this file with a browser extension. XEN does not start a separate browser
and does not read your browser data by itself.

## Steps (Chrome or Edge)

1. Open your normal browser while signed in to the site, for example Facebook.
2. Install a cookies export extension. One example is **Get cookies.txt LOCALLY**.
   It is open source and keeps the data on your PC. Check the extension before you
   install it.
3. Open the site you signed in to, for example `https://www.facebook.com`.
4. Click the extension icon and choose **Export**. Save the file, for example as
   `facebook-cookies.txt`.

Firefox has a similar extension named **cookies.txt**.

## Steps in XEN

1. Open **Settings**.
2. Find **Sign-in cookies (optional)**.
3. Choose **Choose cookies file** and pick the file you saved.
4. Open **Download**, paste the link and choose **Analyze**.

## Notes

- The cookies file is a login key. Keep it private. Do not share it and do not
  commit it to a repository.
- Remove the file or choose **Remove cookies file** in Settings when you no longer
  need it.
- When the sign-in expires, XEN shows **Refresh cookies file**. Repeat the export
  steps and choose the new file in Settings.
- Only download content you have permission to download.
- Older XEN test builds used a separate helper Chrome window and remote debugging
  scripts to make this file. That method is removed because the helper window was
  hard to find behind the app. Use the extension steps above.
