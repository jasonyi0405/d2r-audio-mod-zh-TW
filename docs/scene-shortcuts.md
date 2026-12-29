# Scene shortcuts — current r7 and development history

Current recipe: `scene_shortcuts` r7, opt-in via `--features scene-shortcuts`.
It embeds ten reference layouts and the Act 3/4 waypoint mapping used by the
paired Hub validator. The help key starts the restart chain; the entry HUD
attempts the arrival waypoint action after loading. Overwritten layouts and
the original waypoint table are backed up in the generated Mod. It does not
apply Hub room naming rules. Restart or create a game at an A3, Travincal, or
A4 waypoint. This module uses native game UI messages, without image recognition
or OCR.

The embedded `src/generator/scene_templates/mymod_exact/` files are byte-exact
reference snapshots. Git attributes preserve their original line endings and
whitespace; do not autoformat them, since that changes the validator digests.

The sections below describe earlier iterations and their corrections; r1
timer values and removed toolbar entries are not the current recipe.

## Historical r1

Opt-in feature `scene_shortcuts`, CLI `--features scene-shortcuts`.
The default `all` remains audio + rooms; this module is never implicitly selected.

This reproduces MYMOD's waypoint/restart chain from the **current scene**:
open WaypointsPanelExpansion, open a native-derived waypoint controller at
100ms, request exit + next Hell game at 200ms, unload the entry at 300ms.
The helper retains MYMOD's tabCount=4, defaultTab=2 and
Waypoints:SelectWaypoint control-event wiring. Those values are not level IDs.

The user reports MYMOD returning from Travincal to the next game's Travincal
waypoint after loading. The generated implementation has not yet been verified
in game. Mephisto/Durance and other scenes need separate testing; no third-floor
Mephisto destination is invented.

Both a top HUD button and the existing game Help key trigger the chain. The
HD help layout is replaced, with its original document preserved at
`<name>.mpq/d2rhub-scene-shortcuts-original-help.json`. Keyboard bindings are not
changed. The feature does not modify room automation's keyboard gateways and
does not require audio or room tools. It uses CharacterSelect:LoadCharacter:2,
not named-room creation or the Hub's room-number sequence.

The implementation is isolated in `src/generator/scene_shortcuts.rs`. Minimal,
augment and audio-reuse branches install it and retain its independent feature
metadata. Additive processing preserves the original help backup; unknown
future recipes are rejected instead of downgraded. Hub validates the generated
chain and required files before accepting the output.

Only HD layouts are generated. Existing normal/help functionality is replaced
for this explicitly selected module; legacy graphics and controller behavior
are not certified. In-game scene/waypoint availability and server timing still
apply, and the module does not claim an acknowledged scene transition.


## r2 correction (2026-10-19)

The user observed r1 restarting into Act IV, not Travincal. The original
WPautuexitonekey belongs to the MYMOD help variant labeled return-to-A4.
r2 uses tabCount=3 from CALL/WP-t-autuexitonekey (Travincal), keeping
defaultTab=2. Actual landing still needs an in-game test near an interactable
waypoint; this is not a verified arbitrary-scene restart.
The toolbar now launches immediately as the first HUDWarnings child, before
JCY closes that panel at 8ms. Exact r1 fingerprints can upgrade to r2.


## r3：按已啟用 MYMOD 的完整兩段鏈修正

前段 H/按鈕：原生小站面板 → 100ms 選擇 tabCount=4/defaultTab=2 → 200ms 退出並重建地獄 → 300ms 清理。後段每次進房：HUD 立即開啟獨立 Entry 面板，1 秒後執行 Arrival，後者立即開啟小站面板、100ms 用 tabCount=3/defaultTab=2 選擇崔凡克、300ms 清理。Entry 在1.4秒自行解除安裝，不受 JCY 在8ms關閉 HUDWarnings 影響。傳送清理不再提前解除安裝前段重建控制器。

保持 MYMOD 的行為：每次進房都會嘗試傳送，並非只在按 H 重建後執行，也不是保留任意當前地圖。只有崔凡克參考鏈；實際遊戲落點仍待使用者測試。安裝時去除源 MYMOD 的同用途 OnekeyTravincal HUD 啟動項，避免重複執行。r1/r2 精確指紋可升級至 r3，未來版本拒絕降級。Hub 校驗兩套傳送參數、獨立進房控制器及全部時序。此次不修改使用者的 jcy-x，由使用者自行加工。


## r4：僅保留幫助快捷鍵入口

刪除頂部場景重開按鈕及啟動器，升級舊版時移除本模組的舊工具欄檔案。獨立進房控制器仍在啟動後1秒啟動傳送鏈、1.4秒解除安裝自身；1.4秒是相容實現的生命週期安排，不是MYMOD參數或傳送成功確認，也不代表按H後固定等待1.4秒。r1/r2/r3可升級，實際落點仍需測試。


## r5：直接 HUD 觸發，移除獨立進房控制器

使用者確認：當前啟用的 MYMOD 在崔凡克或 A3 主城能看見小站的位置按 H，可以直接載入下一房間併到達崔凡克；r4 成品卻停在 A4。靜態檔案不能確定失敗發生在哪一步。r5 去掉自行新增的 SceneEntry Panel 和1.4秒解除安裝，恢復參考中的 HUDWarnings 1秒直接啟動 Arrival。JCY 的8ms HUD關閉動作延至1秒，傳送啟動放在關閉前；其餘 HUD 子項保留。這是明確的相容調整，不聲稱已實機驗證。

兩套 waypoint 控制項改用當前 MYMOD 的 WPautuexitonekey/WP-t-autuexitonekey 檔案快照，隨加工器編譯內建；僅重新命名面板/引用和清理計時器，不再從原版控制項拼裝。模板比較測試驗證非計時器欄位一致。舊r1–r4作為升級來源按原配方校驗，新產物要求r5，並拒絕舊獨立控制器、頂部按鈕或1秒前關閉HUD。使用者自行更新jcy-x，本次未修改遊戲目錄。


## r6：原始鏈路檔案照搬，HUD合併單列

已取消自行產生的D2RHubScene控制器。內建當前使用者已確認可用MYMOD的10個原始檔案（幫助頁高畫質/原版、原版小站佈局、CALL目錄輔助面板及QuickHellGamePanel），原位元組寫入成品，不重新命名面板、控制項或訊息。SHA-256清單在Hub resources/scene-shortcuts-v6.json；新增校驗按此清單檢查原樣檔案。覆蓋前的源佈局儲存在d2rhub-scene-original，已有幫助頁備份保留。

HUD不能整體覆蓋，否則會引用源Mod不存在的其他功能。因此保留源HUD內容，移除舊D2RHubScene啟動器，末尾放入MYMOD原來的1秒UnloadPanel:HUDWarnings、1秒OpenPanel:CALL/OnekeyTravincal兩個計時器（順序及重複名稱保留）。JCY的OpenPanel:JcyHudWarnings由1ms改為1秒，這是相容合併，不是原檔案位元組照搬。每次進入遊戲都會嘗試傳送，實際遊戲行為尚待使用者驗證，不能從靜態比較宣稱修復成功。此次未改動jcy-x。

驗證：r1–r5來源校驗、r6新產物校驗、JCY+拾取組合、檔案篡改與HUD衝突拒絕、10個檔案與本機有效MYMOD逐位元組比較均通過。


## r7：補齊配置器強制聯動的 actinfo 小站對應

重新檢查MYMOD配置器的PyInstaller歸檔（僅解壓資料、未執行配置器）找到實際實現文件字串：_apply_onekey_travincal_state 聯動按鈕、HUD文字、actinfo目標與「四幕傳送點修改」；一鍵崔凡克強制勾選該修改，先複製參考actinfo再修改第5行M列（act4/waypoint4）為Act 3 - Travincal。先前r1–r6只關注UI呼叫，未覆蓋該依賴，是明確遺漏。

實際比較：MYMOD act3 的waypoint2/3為Act 4 - Town/Act 3 - Travincal，jcy-x對應仍是Act 3 - Jungle 1/Act 3 - Jungle 2；act4若干額外槽位也不同。jcy-x雖已有act4/waypoint4=Travincal，單這一格並不代表完整參考列表相同。r7按當前可用MYMOD同步act3/act4全部9個waypoint欄位，保留其他幕、其他列及原始檔換行風格；保留覆蓋前actinfo備份。

原版CASC與MYMOD的小站objects關鍵欄位一致；MYMOD與jcy-x的levels逐欄位比較只見聲紋SoundEnv差異，因此本次不覆蓋objects或levels。10個UI原始檔案與r6相同，HUD接入也不新增延時猜測。Hub r7校驗增加actinfo對應檢查，舊版來源仍按舊配方接受。規則篡改測試必須能拒絕恢復為舊第三幕對應的產物。靜態修正補齊了真實配置依賴，最終遊戲落點仍待實測。
