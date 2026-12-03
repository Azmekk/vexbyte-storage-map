# Changelog

## 0.2.8 - 2026-12-03
### What's new
- The app now looks for a new version every time it starts and every 10 minutes while it is open, instead of at most once a day, so you hear about updates right away. "Later" hides the prompt until you next start the app.

## 0.2.7 - 2026-12-03
### What's new
- The fast scan no longer hides your user folder. Folders that Windows tags with extra security information, such as `C:\Users\<you>`, `Downloads` or folders you created, were mistaken for online-only cloud folders, so the treemap showed `Users` as one empty block and their contents were left out. They now show normally, and the cloud file counts in the scan details are no longer inflated.

## 0.2.6 - 2026-12-03
### What's new
- Folders that contain a sparse file no longer look far bigger than they are. Some programs reserve hundreds of gigabytes for a cache or database without writing it, which could make a folder, the treemap and the scan total larger than the whole drive. Such files now count only the space they really take on disk; the file itself still shows its full length and a "Sparse" badge.
- Files compressed by Windows (`compact /exe`, CompactOS or tools such as CompactGUI) now show their real size on disk instead of 0 bytes, in both the fast scan and the normal scan.

## 0.2.5 - 2026-10-28
### What's new
- Expanding or collapsing a folder no longer scrolls the folder list away when a row further down is selected. The list stays where it is and only scrolls when you select a different item.

## 0.2.4 - 2026-10-28
### What's new
- The fast scan no longer stops with "the MFT is too fragmented to be located" on drives where Windows keeps the MFT's attribute list in its own cluster, which is common on system drives that have been in use for a while. The scan now reads that list from the drive and continues.

## 0.2.3 - 2026-10-22
### What's new
- "Your drives" now shows up-to-date used and free space after you clean up a drive, instead of the numbers from when the app started. It refreshes each time you open the page and when you switch back to the app.

## 0.2.2 - 2026-10-19
### What's new
- The "new version available" prompt is wider, so its buttons fit, and shows a download icon instead of the stars.
- The Recycle Bin confirmations are wider, so long file lists are easier to read.

## 0.2.1 - 2026-10-19
### What's new
- A "Restart as admin" button in the top bar, on every page, restarts the app with admin rights so the fast scan is ready without first picking a drive. It shows on Windows while the app runs without admin rights.

## 0.2.0 - 2026-10-20
### What's new
- Vexbyte Storage Map now runs on Linux. Download a .deb (Debian, Ubuntu, Mint), .rpm (Fedora, RHEL) or AppImage (Arch and others).
- The app now tells you when a new version is out and links to what changed.
### Developer information
- Linux backends behind each crate's `platform/` module, and a new `mount_table` crate that reads `/proc/self/mountinfo`.
- Linux packages are built on Ubuntu 22.04 in the release workflow.

## 0.1.3 - 2026-10-01
### What's new
- First public releases for Windows 10 and 11: disk space explorer, fast scan, duplicate finder.
