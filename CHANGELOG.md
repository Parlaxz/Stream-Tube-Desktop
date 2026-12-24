# Changelog

## 1.0.10

### Home

- The Shorts row now has left and right arrow buttons to scroll through its Shorts.

## 1.0.9

### Rooms

- Room settings now has a **Disable history tracking** toggle (off by default). When it is on, videos played in a room are not saved to watch history or resume positions, and playback is not reported to YouTube.

## 1.0.8

### Fixed

- Right-clicking a video after saving a video to a playlist no longer opens the tab manager. Clicking inside a dialog no longer leaves the left mouse button stuck in the "down" state.

## 1.0.7

### Fixed

- Browser sign-in works again. Google refused the sign-in window with "This browser or app may not be secure" because the window was controlled by DevTools; it now opens as a plain browser window, and a hidden copy reads the cookies after sign-in.

## 1.0.2

### Player

- The **LIVE** label in the player controls is now a button. Clicking it jumps to the latest point of a live stream.

## 1.0.1

### Tabs

- A play button beside Home jumps to the currently playing video (accent border while it plays, dim when nothing is loaded).
- Home, the play button and group pills stay pinned to the left edge while the tab rail scrolls.

### Top bar

- Refresh is always visible; only the decorative logo folds away on narrow windows.

### Rooms

- Videos played in a room can be kept out of watch history and resume positions. The option is per device and on by default, so existing setups keep their current behavior.

## 1.0.0

### Upstream

- Desktop code updated through upstream 1.0.6: newer stream extraction with AV1 preference, resume and watch-history reporting fixes, browser sign-in fixes, stronger network fallbacks, and download and import improvements.
- YouTube's JavaScript challenge can be solved with bundled QuickJS when no Deno or Node.js is installed.

### This fork

- Volume scroll, per-video volume boost and buffer controls, the speed wheel popup and caption styling stay as before.
- Sidebar and rail customization, pinned channels, tabs with reopened-tab history, Social, rooms, tray, media keys and the fork updater are kept.

### Notes

- Upstream's rewritten player menus, watch page and subscriptions page are not ported yet; this release keeps the fork's versions.

## 0.13.0

### Sidebar

- The collapsed rail is built from the sidebar menu: History has its own entry, and profiles, account playlists and subscriptions show their icon plus a short label.
- Rail items are slimmer, with tighter vertical padding.
- Settings → Custom Features has a **Sidebar** card with a toggle for every sidebar part (Home, Shorts, Subscriptions, History, Playlists, Downloads, Profiles, account playlists, subscriptions list, You), so each part hides in both the full sidebar and the rail.
- The same card sets the compact-rail label length (**1–8 letters**, default 3) and an **Always show playlist button** switch.
- Right-clicking a profile or playlist (sidebar, Subscriptions page, playlist page) opens the appearance dialog, which now also edits a custom **Short label** for the rail. Empty means automatic.
- Subscribed channels can be **pinned**: pinned channels sort first in the sidebar and rail. Pin from the Channels page **...** menu or the channel page **...** menu.

### Player

- The mouse wheel over the speed control (**− 1x +**) raises and lowers playback speed using the existing Increase/Decrease step settings; touchpads scale smoothly. Wheel elsewhere still controls volume.
- The speed buttons, the speed keys (D/S/R/G by default) and the wheel all show the same top-center speed popup (for example `1.5x`).
- The **In these playlists** button under videos reads **playlist**, uses the accent color when the video is in a playlist and a grey chip otherwise, and an option shows it under every video. Clicking opens the same playlists dialog.

### Fixed

- Arabic video titles render across wrapped lines instead of disappearing on word-flex rows.
- Search suggestions fill the box with the down arrow without refreshing results until you keep typing.
- The channel avatar hover ring stays circular.
- Playlist pages have an X button that removes the video from that playlist.
- Up next titles show hover tooltips.
- Channel pages sort Videos by Latest, Oldest and Popular.
- Below 1000 px the top bar folds non-essential controls into a 3-dot menu, keeping close, minimize, maximize, settings and profile visible.
- Below 900 px the history page moves its side section into horizontal buttons under the tabs.
- Pinned playlists show their icon and color.

## 0.12.5

### Tabs

- Ctrl+Shift+T reopens closed tabs: the last one first, then older ones, each back where it was and in its old folder. The history keeps the last 20 tabs.
- New tabs open at the far right of the tab bar instead of beside the current tab.

## 0.12.4

### Fixed

- Stream Tube now downloads Deno for yt-dlp when no JavaScript runtime (Deno, Node, Bun or QuickJS) is installed. YouTube only releases playable formats after a JavaScript challenge, so age-restricted videos returned storyboards only on machines without one. Settings → Backend & network → Update yt-dlp installs both yt-dlp and Deno.
- A storyboard-only result from the signed-in retry is now an error with a hint: install a JavaScript runtime, or check that the account can play the video on youtube.com.

## 0.12.3

### Fixed

- Age-restricted videos whose anonymous extraction returns only storyboards now retry with the browser sign-in. yt-dlp reports success with no playable formats for these videos, so the sign-in retry was skipped before.
- When the built-in streams fail mid-playback, the player resolves them again through the same signed-in retry instead of an anonymous-only yt-dlp call.
- Innertube formats are kept when yt-dlp returns only storyboards, instead of being discarded.

## 0.12.2

### Fixed

- Age-restricted videos play again. yt-dlp needs a JavaScript runtime (Deno, Node, Bun or QuickJS) to solve YouTube's challenge; Stream Tube now finds an installed one and passes it to yt-dlp, for playback and downloads. Without it, the signed-in retry returned only storyboards.
- When the signed-in retry still fails, the error now says that age-restricted videos need a current yt-dlp with a JavaScript runtime.

### Player

- Changing the volume with the mouse wheel shows the on-screen volume indicator.

## 0.12.1

### Fixed

- The top-bar Social and paper-plane buttons no longer crash the app. They updated the app from inside its own click handler, which GPUI rejects.
- A tab navigated in place no longer keeps its old name, so Search or Shorts tabs stop showing up as extra "Social" tabs.

## 0.12.0

### Social

- Direct messages: send a video to a friend with a start timestamp and a comment, reply in a thread and react with an emoji.
- The relay stores DMs and replays them on login, so an offline friend still receives them.
- The top-bar paper plane opens Messages and shows a dot while unread messages wait; the bell now shows the signed-in YouTube account's notifications.
- The Social page has a Messages tab with threads, video cards at their timestamp and a reply box.

### Playlists

- The seeded "Watch later" and "Favorites" playlists are gone. Saved videos stay as a normal local playlist, and the sidebar shows the account's own Watch later.
- Saving to Watch later writes to the account playlist when signed in, with a local fallback.

### Home

- Settings → Tweaks offers **Native Home** (your browser sign-in and YouTube's order) and **Shuffled Home**; press Refresh on Home to apply a change.
- **Keep Home until Refresh** keeps the same videos and order across restarts, and the cache is per account.

### Player

- Mouse button 4 and button 5 seek back and forward in the video player, the same as the Left and Right arrow keys. Hold a button to keep seeking.

### Windows

- Media keys on keyboards and headsets, and the Windows media overlay, control playback, also while the app runs in the background.

## 0.11.7

### Tabs

- The tab overview grid layout is three icon buttons (Dynamic, 4 columns, 6 columns), right-aligned with the sort control.
- The sort control shows a sort icon and its name. Clicking it again flips between ascending and descending, and the chosen sort also orders the group pills.
- Tab cards always show views, upload time and length.
- Dragging a tab over a group only highlights it; the group expands on a click, not on drag.
- Closing the active tab returns to Home instead of opening a neighbour, which could expand a closed group and start its video.
- The tab that is playing has an accent-tinted background, an accent outline and a headphones icon in the rail and the tab grid.
- Social and Room are pinned tabs that stay right after Home, before group strips, and do not drag into groups.
- Social opens once from a new top-bar button beside the bell; the sidebar no longer lists it, and clicking it again reuses the open tab.

### Player

- Settings → Tweaks has a **Player buttons** card that can hide the captions, screenshot, PiP and mini player, speed controls, theater mode, windowed fullscreen and fullscreen buttons in the player control bar.

### Rooms and social

- The room tab is a full video page: shared player, queue and room settings, with the normal video-page layout. The sidebar becomes a drawer, and theater and fullscreen both fill the window.
- Creating, joining, opening and leaving a room now switch tabs reliably. These buttons could silently do nothing because they updated the window from inside its own event.
- Drag a queue row to reorder it. The row menu also has **Play now**, **Play next**, **Move to top** and **Remove**, and **Paste** fills the add box from the clipboard.
- Rooms show who is in them, with **You · Host**, **Host** and **Guest** roles. Guests announce themselves and are dropped after 12 seconds of silence or when they leave.
- Emoji reactions and **Party**, **LOL** and **Wow** GIF-style bursts float over the room video. The host fans them out to every guest.
- Social is a wider two-column page with one Room card. The big Share card is gone: sharing lives under any video's **Share** button (copy link, share with friends, or send to a saved friend). The friends list no longer has a separate Send button.
- **Your activity** shows the videos you shared, liked or disliked, next to Shared with you and Friends' activity.

### Fixed

- The room tab could panic while opening, which blocked it and some room buttons.
- The fullscreen, theater and windowed-fullscreen buttons now work on the room tab; the room route was not treated as a video page.

## 0.11.6

### Fixed

- Opening a room switches to the room tab; inserting it no longer corrupts the active tab.
- The room tab shows its video, and the mini player no longer duplicates it.
- Settings → About renders the changelog as Markdown instead of raw `#` and `-`.
- Read ahead no longer has a 16 MB floor, and Back cache no longer resets to a hard-coded 12 MiB after a seek; it restores your value.
- Shorts Like/Dislike save the rating, update the account when signed in, and share the activity.
- The tab-bar **+** opens the tab overview instead of doing nothing.
- Social has **Home**, **Room** and **Settings** again; Room is enabled in a room and opens the lobby.
- Reconnecting no longer leaks the old socket or lets a stale disconnect clear the new room.
- Leaving a room closes its tab and stops playback.
- A remote queue can be cleared, and room tabs are not restored without a room session.
- Social Share/Send uses the last video from any tab, not only the active tab.

### Changed

- Changelog corrections: removed the false PiP-on-Settings claim, the delta-shipped-in-0.11.2 claim, and “room right after Home”.

## 0.11.5

### Updates

- The update dialog shows the **delta size** when a patch is available (for example “2.83 MB delta”) instead of the full installer size.
- Each release now publishes patches from **every cached older version**, so updating from a version you skipped still uses a small patch when possible.

## 0.11.4

### Tabs

- A closed group shows only its pill in the rail; the border is hidden.
- **New group** is a **+** button; the label shows only as a hover tooltip.
- The columns and sort pills are text-only, so the empty gap inside them is gone.
- Tab thumbnails use a 16:9 `mqdefault` image: the black bar at the top and the matching cut at the bottom are gone, and thumbnails have a rounded border.
- Home is removed from the tab grid and the non-video pills; the layout count excludes it.
- Dragging a tab over a group expands and highlights that group, and the target group flashes after the drop.

### Social

- The Social page has **Home**, **Room** and **Settings** tabs.
- **Home**: create or open a room, friends' rooms with Join, share what you are watching, shared-with-you and friends' activity.
- **Room**: enabled while in a room; shows the current video, the room queue with play/remove, **Open room tab** and **Leave**.
- **Settings**: relay, token and name, your friend code, add a friend, and the friend list with Invite/Send/Remove.

## 0.11.3

### Fixed

- The top-bar **Settings** button did nothing in 0.11.2. It now opens Settings in its own tab, or switches to the existing Settings tab, and uses the active tab's live route so a stale route cannot swallow the click.
- A tab's stored route stays current after in-tab navigation, so route-based tab lookups no longer match the wrong tab.

### Updates

- Delta updates ship in 0.11.3. This is the first build that can apply an exe patch, so the first effective delta is 0.11.3 → 0.11.4; 0.11.2 clients still need the full installer.

## 0.11.2

### Tabs

- **Tab groups** sit after Home in the rail as collapsible bordered strips that hold their member tabs. Drag a tab onto a group pill to file it; the pill highlights while you drag. **All** in the tab overview shows only ungrouped tabs, and a card fades when it changes group.
- Group names save on Enter, on leaving the name box, and on **Done**, and they survive a restart.
- The tab overview header puts the group pills and the layout/sort controls on one row, removing the empty area left of the badges. Columns cycle **Dynamic → 4 → 6 → 8**; sort cycles **Manual → Length → Recency → Views**.
- Non-video tabs appear as icon pills under the group row, with the name on hover.
- The drag ghost is centered on the pointer instead of hanging from the top of the card. The close X on tab thumbnails is translucent.

### Player

- A video keeps playing when you switch tabs or go Home. Starting another video pauses the previous one.
- **Volume boost** is a toggle that really raises the slider to **500%**; it now raises mpv's `volume-max` instead of only changing the UI.
- **Read ahead** and **Back cache** are text boxes with an **Apply** button.
- The top-bar **Settings** button opens Settings in its own tab (or the existing Settings tab) and leaves the video playing in its tab. The crash from opening Settings while watching is fixed.

### Rooms and social

- Rooms are advertised to friends. Join a friend's room from **Social → Friends' rooms** without an invite.
- A room opens in its own tab and shows the current video and the room queue.
- **Share** is a menu now: **Copy link** or **Share with friends**.
- The Social page hides connection fields when connected, lists friends' rooms, and stays centered.
- Selectable titles and comments have a right-click **Copy selected text**. A link does not open when you have selected text.

## 0.11.1

### Tabs

- **Tab groups**: group pills sit at the top of the tab overview and in the tab rail. Drag a tab onto a pill to file it, drag onto **All** to unfile it. Click a rail pill to collapse or expand its tabs; right-click one to rename it, change its icon or color, or delete it. Groups and membership survive a restart.
- **Non-video tabs** (Home, Settings, Downloads, Social, channels, playlists…) appear as icon pills under the group row, with the name on hover.
- Tab overview layouts now cycle **Dynamic → 4 → 6 → 8** columns, and tabs can be sorted by **Length**, **Recency** or **Views**.

### Player

- A video keeps playing when you switch to another tab or Home. Starting another video pauses the previous one.
- **Volume boost** is a toggle now: it raises the volume slider's cap to **500%** and adds no audio gain.
- **Read ahead** and **Back cache** have sliders in the player's cog menu, with the presets still there.
- The top-bar **Settings** button opens Settings in its own tab (or the existing Settings tab) and leaves the video playing in its tab.

### Reading

- Video titles on cards and under the player are selectable: drag over the text, then copy it.

### Shorts

- Shorts show relative upload times (minutes, hours, days, weeks, months) and a plain date after a year, plus a **New** badge for anything uploaded in the last week.

## 0.11.0

### Watch party

- Rooms open in their **own tab** with their own player and queue. Videos you play in other tabs are no longer shared; only the room tab is synced.
- **Room queue**: add videos by pasting a link (**Add to queue** or **Play now**), click a queue row to play it, or remove a row from its menu.
- **Add to room** on any thumbnail (hover) and on the watch page beside Like/Share, while a room is open. The video menu also has **Add to room queue** and **Play in room**.
- Everyone in the room can pause, seek, change speed, pick the video and edit the queue; the host relays and keeps one clock.
- Invites arrive as a toast and open the room tab.

### Social

- The **Watch party** page is now **Social** in the sidebar. It keeps friends, presence, invites and room creation, and the layout is centered. Friend codes stay hidden until you press **Show friend code**.
- **Settings → Social**: choose what friends can see — **Likes** and **Dislikes**. Everything is off by default; activity goes only to your saved friends through your relay.
- The Social page shows **Shared with you** (videos a friend sent to you) and a **Friends' activity** feed of likes, dislikes and shared videos.
- The top-bar **bell** shows videos friends shared with you; opening it marks them read. The icon shows a dot while something is unread.
- **Share with friends** in any video's menu sends it to all friends. Each friend in Social has **Send**, which shares the video you are watching with that one friend.

### Tabs

- Close a tab from the tab overview with its **X** button or a middle-click on the card. The pinned Home tab stays open.
- Click a channel name in the tab overview to open the channel. Middle-click or Ctrl/Cmd+click opens it in a new background tab.
- Tab overview cards respond on hover and fade out when closed. The overview stays open after a tab closes.
- Background tabs keep channel names and links, including after a restart.

## 0.10.1

### Fixed

- Playback works again: local HLS URLs now carry the proxy's session token. 0.10.0 refused every video with a 403.

### Player

- **Volume boost** in the player's cog menu: **Off**, **+50%** or **+100%**. It applies to the current video only; the next video starts at normal volume.
- **Read ahead** and **Back cache** are now in the cog menu too, with presets from 48 to 768 MB and 8 to 256 MB. They apply to every open player immediately, like the same boxes in Settings → Custom Features.

## 0.10.0

### Upstream sync

- Updated to upstream `bdcab25` (196 commits). Fork features win wherever the two overlap; the rest of the upstream work is included.
- Kept the fork's tab and player model (a player per tab, pinned Home tab) instead of upstream's shared-player tabs.

### Player

- Aspect ratio menu in the player, plus `Z` to cycle: **Auto** finds and crops a film's black bars for 21:9 and 32:9 screens, or pick 21:9, 18:9, 32:9, *Zoom to fill* or *Stretch*.
- Step one frame at a time with `,` / `.` while paused, or **Previous frame** / **Next frame** in the right-click menu.
- The volume bar shows its level as a number; **Settings → Player → Hide volume level** hides it.
- In theater mode, the wheel over the right edge of the player scrolls the page instead of changing the volume.
- Playback keeps the display awake on supported systems, and a stalled decoder (no new frames after a seek) now recovers or reports the error.
- Buffered ranges stay visible after seeking backwards.

### Tabs

- Home is a pinned first tab: icon only, always first, never closed, dragged or navigated away. Opening Home or another page from it opens a new tab.
- Drag tabs to reorder them, in the tab rail and in the tab grid.

### Cards, channels and shorts

- Middle-click or Ctrl+click a channel name or avatar to open the channel in a new background tab; hovering the avatar shows a ring.
- Shorts cards show views and upload date in one line.
- Hover a video title to read it in full.

### Downloads

- Download a transcript as plain text (`.txt`) or timestamped subtitles (`.srt`) from the Download menu. With several caption tracks, pick the language; automatically generated tracks are labelled.

### Languages

- **Settings → General → App language** offers English, Azerbaijani, French, German, Japanese, Kazakh, Russian, Turkish, Ukrainian, Simplified Chinese and Traditional Chinese. YouTube and caption languages follow it until you choose them separately.

### Updates and packaging

- Portable Windows builds can update in place, keeping settings and history.
- The RPM package now requires the libmpv SONAME the app actually links.
- A second launch hands its link to the running instance; the handoff is token-checked.

### Fixes

- Hover previews are positioned when a card is first hovered.
- Slow downloads continue while data arrives.
- Translation fixes for comment reply counts, live chat status and playlist cleanup notices.

## 0.9.0

### Custom Features

- New **Settings → Custom Features** section, between *Player* and *Premium features*.
- Configurable playback speed shortcuts, all respected at runtime:
  - **Increase speed** — default key `D`, with its own step amount (default `0.25`).
  - **Decrease speed** — default key `S`, with its own step amount (default `0.25`).
  - **Reset speed** — default key `R`, returns to `1.00x`.
  - **Default speed shortcut** — default key `G`, applies the configured default speed.
- **Default speed** box: sets the speed videos start at and what the `G` shortcut applies.
- Speed control in the playback bar: current speed between `−` and `+` buttons, placed left of the subtitles button behind a vertical divider. The `−`/`+` buttons use the configured step amounts, and clicking the speed opens the speed menu.
- Each shortcut press shows the same speed popup as before.
- **Read ahead** card: choose the forward and back video buffer sizes in MiB. Each open video tab keeps its own buffer in RAM.
- **App icon** card: pick the window, taskbar and in-app icon from the 21 ReVanced branding icons (AFN, MMT, Revancify, Vanced, Xisr and more), or keep **Default**. Icons show in a grid; the selected one is outlined and applied with **Save**.
- The chosen icon is used for the window and taskbar, desktop/Start/taskbar shortcuts, the Linux menu icon, and the logo inside the app.
- The top bar now shows only the chosen app icon (still opens Home) instead of the "Stream Tube" wordmark.

### Tabs & Navigation

- **Middle-click** a video or short — on home, subscriptions, search results, or the related/queue list — to open it in a new background tab, same as **Ctrl/Cmd+click**.
- **Ctrl/Cmd+click** or **middle-click** any sidebar item (Home, Shorts, Subscriptions, History, Playlists, Watch later, Downloads, channels, Explore, Settings) to open it in a new tab. New sidebar items get this automatically.
- Right-click a video thumbnail opens **Save to playlist**; middle-click now opens the video in a new tab instead of opening that dialog.
- Each tab now has its own player. Switching away from a video tab pauses it but keeps its engine, demuxer cache and exact position in RAM; switching back resumes it without downloading the loaded part again. Closing a tab frees its buffer.
- Opening a video in a background tab loads nothing until the tab is clicked. The tab shows the card title and channel icon only.
- Tabs persist across a full restart: routes, titles, channel icons and the active tab are restored. Video buffers cannot survive a process restart.
- The tab bar has a grid button, and **left+right click anywhere** opens the same tab overview. The grid fills 90% of the window in both directions and is scrollable.
- The grid shows video thumbnails (icons for other pages), with the channel avatar under each video thumbnail. Click a tile to switch to that tab.
- Hovering a video tab in the tab bar shows its thumbnail.
- The grid uses **6 columns** by default. The **Dynamic** toggle switches to a square-ish layout (`rows = floor(sqrt(n))`, `columns = ceil(n / rows)`). The choice is remembered.
- The 12-tab limit is removed.


### Home Page preservation

- The top-bar **pin** keeps the home feed through reloads: while it is on, a refresh keeps the page and scrolling only appends new videos.
- **Settings → Custom Features → Home Page preservation** chooses the mode:
  - **Pin button** — the top-bar pin decides (default).
  - **On hard refresh and close** — the feed is kept, but a manual refresh or an app restart reloads it.
  - **Off** — reload with the page.

### Subscription profiles

- Profiles group subscribed channels into separate feeds. Create them under **Subscriptions → Manage**; nothing is uploaded.
- Profiles appear in the **Subscriptions** feed and in the sidebar. Clicking a sidebar profile opens its feed and refreshes it.
- The sidebar **Subscriptions** section collapses with a chevron, and the collapsed state is kept between launches.
- Pinned playlists now sit above **Subscriptions** in the sidebar.
- **Settings → Custom Features → Subscription profiles** adds a **Refresh time** choice (default: 1 hour). A profile's feed reloads when its cache is older than that.
- **Import profiles** from a PocketTube subscriptions CSV (`Title, Link, Subscribers, Groups`). Grouped channels are subscribed and added to their profiles.

### Player & Scrolling

- **Scroll wheel over the video** changes the volume by 3% per notch. It works while the video is paused and in fullscreen. The up/down arrow keys still change the volume by 5%.
- **Middle-click empty space** on a page starts browser-style autoscroll. A middle click on a video still opens it in a new tab instead. Move the pointer up or down to scroll. The speed follows the distance from the click and has no upper limit. A marker shows where the click was. Another middle click, any other click, or leaving the window stops it.

### Thumbnails

- The `⋮` menu on video cards and the watch page now has **Copy thumbnail**, below **Copy link**. It copies the thumbnail image itself to the clipboard.
- Copied images also use the standard Windows `CF_DIB` format, so they paste into Explorer, Paint, .NET apps and clipboard history.

### Playlists

- Pin a YouTube playlist with the pin button on its card in **Playlists**; pinned playlists show in the sidebar.
- The sidebar lists only pinned playlists. A **Show N more** row reveals the unpinned ones.
- Hovering a video thumbnail shows **Watch later** and **Add to queue** buttons.
- **Save to playlist** lists local and YouTube playlists with checkboxes. The checkboxes show which playlists already contain the video, and those playlists are listed first.
- Left-click a playlist to save and close the dialog. Right-click its checkbox to toggle it without closing.
