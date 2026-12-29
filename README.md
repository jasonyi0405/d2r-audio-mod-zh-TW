# 個人修改版

這是以作者 gjy991229 的 [d2r-audio-mod](https://github.com/gjy991229/d2r-audio-mod) 為底修改的個人版本，不是官方版本，只給同一位維護者修改的 [D2RHub](https://github.com/jasonyi0405/D2RHub-zh-TW) 使用。底本是作者 D2RHub 1.0.9 使用的 commit `fef376dc09df25c39b7d1fbd0eb40093eb2fc371`，版本號仍是 1.4.0-beta.31。這個版本的問題請不要回報給作者。

## 和作者版本的差異

| 項目 | 作者的版本 | 這個版本 |
| --- | --- | --- |
| 雙擊 Esc | 離開後直接開下一局地獄 | 預設只退回大廳，可以改成直接開下一局 |
| 敵對處理 | 雙擊 Esc 後重開 | 只退回大廳 |
| 暫停選單 | 一律用遊戲原版重建 | 可以保留來源 Mod 的選單 |
| 導航包能不能用 | 不核對遊戲版本 | 逐項核對遊戲原版檔案，不符就停止 |
| 導航的場景檔 | 整份加入 | 只加入導航自己的內容 |
| 小地圖單位圖示 | 小地圖和步行模式一律換成原版，其他模式保留 Mod 的 | 每種模式都一樣：尺寸和原版相同就保留 Mod 的，否則換回原版 |
| 自己匯出的導航 | 沒有另外處理 | 接受，並依內容標示來源 |

### 雙擊 Esc 和敵對處理

- 雙擊 Esc 模組是 r5。遊戲中 0.5 秒內按兩次 Esc，只離開遊戲、返回大廳，不載入角色，也不建立下一局。
- `--esc-action next-game` 讓雙擊 Esc 離開後，用同一個角色開始下一局地獄；`--esc-action lobby` 是退回大廳。沒有指定時，沿用來源 Mod 原本的動作。
- 敵對模組是 r2，一律只退回大廳。作者的 r1 成品可以當作來源升級。
- 單擊 Esc、逾時返回，以及房間工具的建立和加入，都維持作者的流程。

### 暫停選單

- `--keep-source-pause` 會以來源 Mod 的暫停選單為底，再加入房間工具的入口。預設關閉，行為和作者版本相同。
- 選單裡的定時器，以及不再適用的 Esc 提示文字會移除；單擊 Esc 改為返回遊戲。其他按鈕和外觀保留。
- 原檔存在成品 `.mpq` 裡的 `d2rhub-pause-original`，之後增加功能時會用到。已經被舊版加工蓋掉、又沒有原檔的 Mod，要從原始 Mod 重新加工。

### D2RNav 導航

- 寫入任何東西以前，先拿遊戲原版的 5 個著色器、3 個地磚檔和相關資料表，和導航包依據的內容比對。相符就能用，不看遊戲版本號；不符就停止，並說明是哪個檔案。
- 資料表只接受在最後新增的列，以及怪物的技能和光源欄位；改到其他地方就停止。
- 導航包替換了還沒有核對過的遊戲檔案時，也會停止。
- 導航包的場景檔取自國服，有些擺設和國際服不同，所以只把導航自己的內容併入遊戲或 Mod 的場景檔。
- 成品會寫入這台電腦的遊戲版本號（`data/global/dataversionbuild.txt`）。
- 單位圖示尺寸和遊戲原版相同時，保留來源 Mod 的圖示；不同時 D2RNav 認不出來，所以換回原版圖示，並寫在報告裡。這條規則用在全部導航模式，包括「小地圖 · 步行」。

### 使用前要知道的事

- 用作者版本加工過的 Mod，要重新加工並重新啟動遊戲，才會換成這裡的行為。
- 開發用的電腦沒有安裝遊戲。加工流程有程式測試，但成品在遊戲裡的效果還沒有確認。

對應的 Hub 版本用相同名稱的標籤標示，例如兩邊的 `r25`。授權和署名沿用作者的。以下保留作者原本的說明。

# 1.4.0-beta.28

聲紋配方 r10 修復崔凡克神殿環境音覆蓋區域聲紋的問題，並相容空白輕量預設。

# 1.4.0-beta.27

新增 JCY 背包與倉庫加工和場景聲紋支援。Hub 按需校驗並傳入外接預設，命令列可透過 `--inventory-preset` 指定檔案。

# 1.4.0-beta.26

聲紋配方 r8：僅主城與主介面參與累計計時，高頻訊號每 0.5 秒重複；相容 LiteHub 空背景，保留舊掉落解碼。加工器隨 D2RHub 0.9.123 發布。

拾取模組r4：120/75=1.6倍縮放，不透明主體居中偏移(-0.8,2.4)，跟隨頭像縮放。原版獨立模組顯示效果已由使用者驗收。

# D2R Audio Mod

本專案是 D2RHub 內建的 Mod 加工器原始碼。產生和加工讀取源 Mod 與遊戲資源，輸出獨立結果；MPQ 解壓會備份原包並進行可恢復轉換。加工器不讀取 Hub 帳號或資料庫。

加工器隨 D2RHub 安裝包發布，不再獨立發布 EXE，也不做 Hub 軟體版本互認。功能相容性按模組協議校驗。LiteHub、BoHub、NullHub 的內建產生仍已移除，已有成品可作為源 Mod。

## v1.4.0-beta.23 · 2026-10-29

隨 D2RHub v0.9.119 內建發布。聲紋組升級至 r5，新增地區環境聲紋；v7 掉落接收與自檢改進，整體配方仍為 r26。舊聲紋 r4 可繼續用於掉落辨識，在 Hub 中提示模組更新；升級地區聲紋需要重新加工。

以下為歷史版本說明。

## v1.4.0-beta.22 · 2026-10-20

隨 D2RHub v0.9.115 內建發布。

- 整體成品配方 r26、聲紋組 r4：只加工掉落聲音並輸出完整 OCR 地區目錄，不產生地區、TZ 或主介面聲音；舊場景聲紋成品須從原始來源重做。
- 新增可選敵對重開、玩家屍體拾取按鈕和場景重開，預設 `all` 仍僅包含 audio + rooms。
- MPQ 解壓、恢復與驗證工具保留。
- 建立保留原 10ms 開啟暫停、50ms 退出/提交/關閉，並預設地獄。
- 房間模組 r33：加入按鈕和 Enter 直接傳送 `JoinGame:JoinGame`，沒有退出中轉。
- 雙 Esc r4：恢復基準 HUD 清理行為。
- 事件 CLI 無需呼叫方身份；模組結構與版本由使用方檢查。

## 歷史：v1.4.0-beta.18 局內建立預設地獄

- 局內建立表單開啟後 50ms 傳送一次 `CreateGame:SetDifficulty:2`，保留房名輸入焦點及之後手動切換難度的能力。該初始化從房間工具 r29 引入，當前 r30 同時包含建立／加入的延遲提交調整。
- 預設難度節點只加入 `D2RHubInGameCreateGamehd.json`；大廳與加入表單不注入該節點。重複加工保持單個節點，舊成品需重新加工並重啟遊戲。
- 產生、結構校驗不能代替實機驗收：需驗證首次及重複開啟、手動改難度、未解鎖地獄的角色，以及實際房間難度。
- 發布時應使用此版本重新建置加工器和配套成品，再由 D2RHub 發布流程產生真實的下載地址、大小及 SHA-256。當前已發布資源目錄仍對應舊版，不能只改版本標籤冒充新產物。

## v1.3.4 更新

- 相容源 Mod 用空白、BOM 或純註解 JSON 遮蔽符文/物品實體、落地狀態機和物品對應的情況。需要本機遊戲資料作為基線；只為選中的聲紋功能建置無模型實體和私有狀態機，保留共享遮蔽檔案及未選物品的裁剪策略。
- 必需骨骼或動畫也被置空時，將遊戲基線複製到聲紋專用路徑，不恢復共享資源。被遮蔽狀態機的原聲音與視覺事件不會恢復。
- 正常 JSON/JSON5 繼續保留源定義；精簡實體缺少依賴列表時只補狀態機引用。非空語法錯誤、型別錯誤及不支援的狀態轉場仍明確失敗，不透過恢復整套原版資源掩蓋問題。
- 保持現有 v7 協議、聲紋組 r3 和成品重用規則不變。本次覆蓋產生和資源結構檢查；無模型實體在遊戲內的實際聲紋觸發仍需執行驗證。

## v1.3.3 更新

- 發布獨立 Windows 執行檔，並公開產生器及 v7 協議原始碼；版本號與 D2RHub 分別維護。
- 包含房間工具配方 **r28**：大廳使用原生建立/加入表單，局內使用獨立表單，退出與下一步操作沿用 JCY 的同一時點順序提交。
- 從本機遊戲重建兩份高畫質暫停選單，三個局內按鈕始終隱藏，雙擊 Esc 下一局地獄改為獨立可選模組；舊房間工具升級時更新局內表單，未變化且驗證完整的聲紋組可重用。
- 本次發布保持聲紋 v7 協議、整體產物 r25 和聲紋組配方版本不變，房間工具組升級為 r28；產生器軟體版本不等於產物或功能組版本。

產生器也可作為獨立 sidecar 被接收軟體呼叫。呼叫方必須顯式傳入遊戲目錄、源 Mod 與輸出名稱；產生器仍不會自行讀取或修改呼叫方配置。標準輸出會逐行返回 `progress`、`completed` 或 `error` JSON 事件，便於顯示真實進度。

## 簡單介面

局內「下一局、建立房間、加入房間」三個按鈕始終不可見，不再提供顯示開關，也不繼承舊成品的顯示選擇。獨立選擇 `esc-next-game` 後，局內 0.5 秒內雙擊 Esc 進入下一局地獄；單擊開啟暫停選單，超時後 Esc 正常返回遊戲。`Esc → 左/右兩次 → Enter` 仍可建立/加入房間，D2RHub 背景跟房使用此入口。舊成品需重新加工並重啟遊戲。

直接雙擊 `d2r-audio-mod.exe`。介面只有三個輸入：

- **源 MOD**：可留空；留空時產生獨立最小 MOD，選擇後則保留源 MOD 內容並附加所選功能。
- **產生的 MOD 名稱**：預設 `D2RAudioTelemetry`，只使用英文字母、數字、`-`、`_`。
- **輸出目錄**：選擇遊戲安裝目錄中的 `mods` 資料夾最省心；如果選擇遊戲安裝目錄本身，介面會自動改為其 `mods` 子目錄。

獨立 GUI 預設產生掉落聲紋、完整 OCR 地區目錄和局內房間工具；D2RHub 或命令列可用 `--features audio`、`--features rooms`、`--features esc-next-game`、`--features hostile-restart`、`--features scene-shortcuts`、`--features party-loot`、`--features death-exit` 或逗號組合按需選擇。雙 Esc、敵對重開、場景重開、拾取按鈕與死亡退房均需顯式選擇，不包含在預設 `all` 中。r26 清單按功能組記錄獨立版本和參數指紋。音訊組 r4 不再產生地區、TZ、主介面聲音，僅保留掉落，敵對提示由獨立的 `hostile-restart` 模組處理；場景交給 D2RHub OCR。舊場景音成品必須從未加工原始來源重做，不能作為乾淨基線。相同新版聲紋組在參數和全部檔案校驗一致時可以重用。源 MOD 永遠不會被覆蓋。

選擇 `rooms` 時只加入隱藏的建立/加入入口；選擇 `esc-next-game` 才啟用雙擊 Esc 下一局地獄，兩者可獨立或組合使用。當前房間工具 r33 保留大廳與局內表單分離：大廳恢復原生提交；局內建立透過 10ms 開啟暫停、50ms 排隊退出／建立／清理，預設地獄；局內加入的按鈕和 Enter 直接傳送 `JoinGame:JoinGame`，不走退出控制器。獨立雙 Esc r4 保留暫停選單的 0.5 秒接收時段，超時後正常返回遊戲。

局內房間工具配方 r25 將 `pauselayouthd.json` 與 `pauselayoutgardenhd.json` 整份替換為從當前 D2R 遊戲原版重建的佈局，再注入房間工具。源 Mod 在這兩份檔案中的自訂外觀、按鈕、Esc 快捷行為、定時器和訊息鏈均不再繼承；獨立模組 `esc-next-game` 在暫停選單開啟後啟用 0.5 秒的隱藏 Esc 接收入口，觸發下一局地獄；超時後 Esc 透過 `ReturnToGame` 返回遊戲，點選其他原生選單動作會先清除雙擊狀態。加工 `rooms` 必須能讀取有效的 D2R 遊戲目錄（含 `.build.info` 與 `Data`）；原版資料不可用時明確報錯，不回退到源 Mod 的暫停佈局。

三個工具欄按鈕始終隱藏，暫停選單保留無操作安全焦點，所有原版按鈕的左右導航匯入建立/加入安全入口。自動流程用 `Esc → 左/右兩次 → 確認` 開啟表單，隨後透過 F13 呼叫原生 `CfgChat` 文字態，Tab 切換密碼並提交。已有 r21-r31 房間工具需要重新加工升級，D2RHub 仍按舊配方讀取它們作為升級來源。重建範圍僅為上述兩份高畫質暫停佈局，其他檔案中的介面或外部按鍵指令碼不屬於這項接管範圍。

`rooms` 配方 r23 同時加入大廳背景的「按 Esc 鍵返回」提示，沿用 JCY 的暗金色、120 字號、水平/垂直居中樣式及水平 -50 偏移。已有 JCY 提示會原位更新；其他大廳佈局保留完整內容，並在背景下方加入螢幕錨點為 (0.5, 0.45) 的提示層。源 Mod 缺少大廳佈局時從遊戲資料補齊。重複加工不會疊加提示；這條提示依附大廳背景，不偵測黑屏，也不改變 Esc 行為。

選擇 `death-exit` 時會保留源 Mod 或原版的完整死亡介面，只移除舊式的 `PanelManager:OpenPanel:exitgame` 定時入口並追加具名入口。死亡對話框出現 10ms 後開啟 `D2RHubAutoExitOnDeath` 獨立面板，再等待 100ms 傳送 `PausePanelMessage:ExitGame`。重複加工不會疊加定時器，也不會覆蓋遊戲原生 `exitgamehd.json`。能力指紋不包含啟停狀態；加工已有 Mod 時會保留源 Mod 的實際啟停狀態，日常啟停由 D2RHub 在具體 Mod 條目中只修改啟動定時器。該功能只能在死亡判定後自動離開當前遊戲，不能避免死亡、撤銷懲罰或挽救專家模式角色。

加工始終採用「新產物」策略：先把源 Mod 複製到事務臨時目錄，再對資料表和佈局做結構化合併，全部驗證通過後才一次性提交為另一個 Mod。源 Mod 永不改寫；同名輸出已存在時也不覆蓋，而是產生 `-2`、`-3` 等新名稱。源內容與 D2RHub 功能沒有衝突時原樣保留；對 D2RHub 必須擁有的聲紋欄位、具名佈局節點、輸入框焦點和安全鍵盤入口，只在新產物內以當前配方值更新。任何必需資源無法解析時整次加工失敗並丟棄未完成產物，不留下半成品。

加工現有 Mod 時不要求它包含完整遊戲資料表。`misc.txt`、`sounds.txt` 與供 OCR 地區目錄使用的 `levels.txt` 會逐個解析：源 Mod 提供的版本優先保留，缺失的檔案才從 `--game` 指向的本機 D2R 資料中補齊。因此只改動少量資料表的輕量 Mod 也可以直接加工。

這四張源 Mod 資料表相容 UTF-8（含 BOM）、UTF-16 LE/BE、GBK/GB18030 與常見 Windows ANSI 編碼。產生器只在記憶體中解碼，絕不改寫源 Mod；新 Mod 中實際加工的資料表統一輸出為 UTF-8。

HD 實體、狀態機、物品對應、地圖在地化與 `modinfo.json` 優先按標準 JSON 讀取；若源 Mod 使用註解、未加引號的鍵、單引號或尾逗號等 JSON5 寫法，加工器會相容讀取並將實際改寫的檔案輸出為標準 JSON。資源內容不會因為寬鬆語法而被跳過或替換成原版。

源 Mod 用 0 位元組 FLAC 表達靜音時，加工器會保留靜音語義並只寫入週期聲紋，不會嘗試解碼空檔案或回退到遊戲原聲。

## 命令列

常用示例：

```powershell
# 從本機遊戲建立最小 Mod（預設完整 OCR 地區目錄、全部掉落類別）
d2r-audio-mod.exe minimal --game "C:\Program Files (x86)\Diablo II Resurrected"

# 自訂產生名稱；目錄、.mpq 名稱和 -mod 參數都會使用此名稱
d2r-audio-mod.exe minimal --game "C:\Program Files (x86)\Diablo II Resurrected" --name "MyAudioMod"

# 在 jcy Mod 上附加聲紋，輸出到遊戲 mods 目錄
d2r-audio-mod.exe augment --source "D:\Mods\jcy.mpq" --game "C:\Program Files (x86)\Diablo II Resurrected"

# 只加工符文、鑰匙和器官
d2r-audio-mod.exe augment --source "D:\Mods\jcy.mpq" --track runes,keys,organs

# 只產生局內房間工具，不產生任何聲紋
d2r-audio-mod.exe minimal --game "C:\Program Files (x86)\Diablo II Resurrected" --features rooms

# 從當前 r26／聲紋 r4 成品補充房間工具；已驗證且未變化的聲紋直接重用
d2r-audio-mod.exe augment --source "D:\Mods\MyAudioR26" --game "C:\Program Files (x86)\Diablo II Resurrected" --features rooms --name "MyAudioAndRooms"

# 只加入死亡後自動退房；不會產生聲紋或房間工具
d2r-audio-mod.exe minimal --game "C:\Program Files (x86)\Diablo II Resurrected" --features death-exit --name "DeathExitOnly"

```

執行 `d2r-audio-mod.exe help` 檢視完整參數。產生完成後，按工具輸出的 `-mod ... -txt` 參數自行啟用新 Mod。

### 功能組與版本邊界

r22 是獨立功能組體系的起點。產生結果同時寫入 `d2rhub-mod-manifest.json`，並保留同內容的 `audio-telemetry-manifest.json` 相容別名。清單中的 `feature_groups` 是可擴充陣列，而不是固定的「全功能版本號」；每一項包含：

- `id`：穩定功能標識，例如 `audio_telemetry`、`in_game_room_tools`、`esc_next_game`、`auto_exit_on_death`。
- `recipe_version`：只在該組產生邏輯發生不相容變化時遞增。
- `fingerprint`：標識該組已安裝能力的配方參數；執行時啟停狀態不寫入能力指紋。
- `reused_from_source`：本次是否直接重用了已經完整核對的來源產物。

加工是「增加或更新所選組」，不是刪除未選擇組。以當前 r26 成品為來源時，來源中未選擇、但清單有效的其他功能組及其未知未來組會原樣保留；因此繼續增加新功能組時，不需要改變現有清單結構或重做無關組。

r22–r25 是歷史環境音場景配方。r26 不會把其殘留場景／TZ／主介面聲紋當作乾淨來源繼續增補；應回到原版或未經加工的源 Mod 重新產生。當前 r4 聲紋組參數和檔案都一致時可重用，其他已知模組遇到未來版本或未知指紋時拒絕降級。產生器軟體版本、整體成品配方和各功能組版本分別維護。

### 聲紋重用判定

聲紋組只有在以下內容全部一致時才重用：聲紋組配方版本、v7 協議、區域覆蓋、跟蹤類別、增益參數、區域/物品目錄，以及清單宣告的每個聲紋檔案。任一項缺失或變化都會拒絕重用。重用成功時不會重新編碼、覆蓋或用新空檔案替換已有 FLAC；產生報告會把 `audio_telemetry.reused_from_source` 標為 `true`。

如果只需要局內房間工具，應從原版或未加工 Mod 選擇 `--features rooms`；產物不會產生聲紋、區域目錄或物品目錄。如果以當前 r26／聲紋 r4 成品為來源再加入 `rooms`，原聲紋在完整校驗通過後保留並重用；r22 舊聲紋來源會拒絕增補。

`--name` 只接受 ASCII 字母、數字、連字元和底線，例如 `MyAudioMod` 或 `jcy-Audio`。若同名目錄已存在，工具仍不會覆蓋，而會自動產生 `-2`、`-3` 等字尾；請以本次輸出的啟動參數為準。

加工擴充物品時，工具為每個代碼克隆獨立實體和狀態機，並同步複製其普通/低配背包 sprite；這既保留模型與物品圖示，也允許原本共用同一實體的物品使用不同聲紋。當前不產生主介面聲音，也不產生選單結束場景的訊號。

### 背包與倉庫

帶有預設的加工器可透過介面或 `--features inventory-stash` 將高畫質鍵鼠背包和倉庫替換為經確認的 JCY 參考樣式，包括貼圖、內嵌的 3×4 方盒和轉化按鈕。加工時無需安裝 JCY。共享倉庫預設保留 9 頁直達，源 Mod 已有 10 或 11 頁時沿用。舊外掛方盒和獨立迷你方盒入口會被清理。若源 Mod 的實際儲物格數與參考貼圖不同，加工會提示對應錶行，保留源 Mod。

使用 D2RHub 加工時，按需下載並校驗預設。獨立執行加工器時，可傳入 `--inventory-preset`，或把預設檔案路徑設為環境變數 `D2RHUB_INVENTORY_PRESET`。獨立 GUI 從該環境變數讀取路徑。可用 `scripts/pack-inventory-preset.py` 從已加工好的 11 頁與 9 頁參考 `.mpq` 匯出預設，素材檔案留在原始碼儲存庫之外。

## 新增獨立模組

| CLI 功能 | 功能組 | 行為與依賴 |
| --- | --- | --- |
| `hostile-restart` | `hostile_auto_restart` r1 | 保留敵對原音並加入 v7 控制標記 `type=11,id=1`；自動包含雙 Esc。僅修改四條敵對聲音對應，不依賴掉落或場景辨識。 |
| `party-loot` | `party_loot` r2 | 合併 MYMOD／JCY 的原生玩家行拾取按鈕；其他來源增加獨立列表。無需影像辨識，不自動授予所有玩家權限。 |
| `scene-shortcuts` | `scene_shortcuts` r7 | 需在 A3、崔凡克或 A4 小站處重開或創房。使用原生面板鏈並同步第三、四幕小站對應，替換幫助頁並保留備份，無需影像辨識。 |

場景重開需在 A3、崔凡克或 A4 小站處重開或創房；場景重開與左側玩家屍體拾取按鈕均使用遊戲原生流程，無需影像辨識或 OCR。實現與各輪調整見 [場景重開說明](docs/scene-shortcuts.md)。舊版 r1–r6 的已知指紋支援重建升級；未知未來配方拒絕降級覆蓋。

```powershell
# 只加工敵對提示與雙 Esc
.\target\release\d2r-audio-mod.exe minimal --game "C:\Diablo II Resurrected" --output "D:\ModBuild" --name HostileReview --features hostile-restart
# 組合房間工具、場景重開與原生拾取按鈕
.\target\release\d2r-audio-mod.exe minimal --game "C:\Diablo II Resurrected" --output "D:\ModBuild" --name RoomTools --features "rooms,scene-shortcuts,party-loot"
```

在 Hub 中選擇「同名加工源 Mod」時，產生器仍寫入獨立暫存目錄，由 Hub 校驗後保留原始備份並執行同名替換；產生器本身不會原位覆蓋源目錄。

## 儲存庫邊界

- `src/` 只包含 Mod 的建立、加工和命令列入口。
- `crates/d2r-audio-protocol/` 是生產端使用的版本化音訊協議實現。
- `protocol/` 儲存生產端與任意接收端都可實現的 v7 格式約定。
- 本儲存庫不引用 D2RHub 原始碼或本機的 D2RHub 儲存庫路徑；接收端只需實現同一協議並讀取產生 Mod 內的清單。
- 接收軟體可以打包並呼叫編譯後的產生器，但帳號選擇、啟動參數修改和結果複核必須由接收軟體自行完成；這不改變兩個程式碼庫的獨立性。

## 從原始碼建置

```powershell
git clone https://github.com/gjy991229/d2r-audio-mod.git
Set-Location d2r-audio-mod
cargo build --locked --release --locked
```

Windows 建置需要 Rust stable 的 MSVC 工具鏈、Visual Studio C++ Build Tools 與 Windows SDK。原始碼自帶協議實現，Cargo 會按鎖檔案下載依賴；建置不需要 D2RHub 儲存庫。產生 Mod 時仍需你自己的遊戲安裝或源 Mod 資源。

發布檔案為 `target/release/d2r-audio-mod.exe`。儲存庫不包含產生出的 Mod、遊戲資源或建置目錄。

Windows 下游戲安裝目錄、源 Mod 與輸出目錄均支援中文、空格及 Windows 允許的特殊字元。新 Mod 名稱仍僅允許 ASCII 字母、數字、`-` 和 `_`，以相容 D2R 的啟動參數與 Mod 目錄約定。

## 開發驗證

提交前執行 `cargo fmt -- --check`、`cargo clippy --all-targets --all-features -- -D warnings` 和 `cargo test`。

房間工具整合測試需要本機原版 CASC。設定 `D2RHUB_AUDIO_GAME_ROOT` 為遊戲安裝目錄後，執行 `cargo test room_tools -- --ignored`，驗證獨立房間工具、聲紋保留、原版暫停選單和重複加工。測試僅向臨時目錄輸出，不修改已安裝 Mod 或啟動遊戲。缺少原版資源時拒絕加工的回歸測試包含在預設測試中。

## English

D2R Audio Mod is the MIT-licensed processor bundled with the D2RHub installer. Source remains in this repository. Compatibility uses module protocols rather than paired application versions.

Double-click the executable for its standalone UI, or use `minimal` / `augment` with `--features audio`, `rooms`, `death-exit`, or a comma-separated selection. Death-triggered exit is an explicit opt-in and is excluded from the default feature set. The generator creates a new output Mod, preserves the source, and never reads D2RHub accounts or settings. Enable the generated Mod using the launch arguments shown in its result.

This processor ships inside D2RHub 0.9.112. Room-tools r33 keeps the create timing and submits joins through the native JoinGame message. Double-Esc r4 removes the persistent HUD receiver-close timer; see [the r33 contract](docs/room-tools-r33.md). Existing Mods must be regenerated and the game restarted. Audio protocol v7 and the overall r25 output format are unchanged. Build with `cargo build --release --locked` using Rust and the Windows MSVC build tools; see [protocol/](protocol/) for the receiver-independent audio specification.

Diablo II: Resurrected and Battle.net are trademarks of Blizzard Entertainment. This is an unofficial project; the MIT license covers this repository's code, not Blizzard game resources or third-party Mod assets.

常規驗證包括產生器及獨立協議 crate 的測試；依賴原始遊戲資源的測試預設忽略，只顯式執行時讀取本機遊戲資料。

```powershell
cargo fmt --all -- --check
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo test --locked
cargo test --manifest-path crates/d2r-audio-protocol/Cargo.toml
```

根目錄 `Cargo.lock` 固定加工器依賴；獨立協議庫測試產生的區域性鎖檔案只用於本機，不納入原始碼。
