# MPQ 解壓與恢復 CLI

實現位置是 **d2r-audio-mod 加工器**。StormLib 已靜態連結在加工器中；Hub 只需呼叫命令、消費進度和結果，不需要 StormLib DLL，不負責轉換事務。

## 呼叫方式

```powershell
d2r-audio-mod.exe hub-compatibility
d2r-audio-mod.exe capabilities --json
d2r-audio-mod.exe unpack-mpq --source 'D:\Games\D2R\mods\mini\mini.mpq' --events
d2r-audio-mod.exe recover-mpq --mod-directory 'D:\Games\D2R\mods\mini' --events
d2r-audio-mod.exe unpack-mpq --help
d2r-audio-mod.exe unpack-mpq --licenses
```

必須使用絕對路徑及標準 `<名稱>/<名稱>.mpq` 佈局；外層名稱和包名忽略大小寫匹配，保留實際拼寫。下載目錄若叫「mini一鍵退出」，先安裝到 `mods/mini/mini.mpq`，再呼叫轉換。轉換不替使用者重新命名 Mod。

`--events` 輸出逐行 JSON：progress、completed、error。`--json` 或省略輸出選項時成功輸出單個結果 JSON。退出碼 0 成功，2 失敗；失敗診斷在 stderr，events 模式的操作錯誤同時輸出結構化 error。兩種輸出選項不可同時使用。

capabilities 返回 mpq_unpack_v1、mpq_recover_v1；不支援的舊加工器不能執行這一步，但原目錄源加工邏輯不受影響。

## 檔案佈局

```text
mini/
  mini.mpq/                         轉換後的源目錄
    modinfo.json
    data/...
  back/<UUID>/
    mini.mpq                        原包，內容不變
    files.json                      資源路徑、原名稱位元組、長度、SHA-256
    conversion.json                 最終轉換記錄
  .d2rhub-mpq.lock                   跨程序互斥檔案；存在不等於被佔用
```

解壓先在 `.d2rhub-unpack-<UUID>/payload` 中完成，校驗通過後備份原包並提交目錄。提交重新命名不覆蓋已有目標。活動日誌 `.d2rhub-unpack.json` 由加工器維護；呼叫方不要修改或刪除。

`(listfile)`、`(attributes)`、`(signature)` 不進入目錄資源樹，原包備份仍完整保留這些內容。所有零位元組資源均保留。外層目錄其他檔案不變。不會複製出多餘的 `mini/mini.mpq/mini/mini.mpq` 層級。

## 名稱與支援範圍

- 正常 UTF-8 檔名原樣保留。
- 非 UTF-8 路徑元件逐位元組處理：非 ASCII 位元組及 `%` 編碼為 `%XX`，不猜測 GBK 或本機內碼表。原名稱十六進位儲存在 files.json；結果 escaped_file_names 明確列出對應。
- 這與某些舊 MPQEditor 版本的混合 Latin-1 轉義名稱可能不同。樣本 mini.mpq 有 1 項此類名稱，內容已通過原名稱位元組對應與 GUI 結果驗證。轉義名不承諾與包內名稱具有相同的遊戲引用語義；呼叫方應展示此對應提示，不能隱藏。
- 缺少可解析原名稱而出現 FileXXXXXXXX.xxx 佔位項時拒絕轉換；不借助 GUI 提取目錄、不下載或猜測 listfile。
- 修補檔條目、非中性 locale、無法無損表示的條目別名不支援。上限為 100 萬有效條目、64 GiB 解壓資源；超限在提交前拒絕。
- 拒絕越界路徑、Windows 裝置名、ADS、大小寫檔案衝突、檔案/目錄衝突、連結及重解析點。根目錄必須直接有有效 modinfo.json 物件及 data 資源。

## 結果合同

completed.report 的轉換結果包含：

```json
{
  "schema_version": 1,
  "status": "converted",
  "mod_name": "mini",
  "mod_directory": "D:\\Games\\D2R\\mods\\mini",
  "mpq_directory": "D:\\Games\\D2R\\mods\\mini\\mini.mpq",
  "backup_path": "D:\\Games\\D2R\\mods\\mini\\back\\<UUID>\\mini.mpq",
  "transaction_id": "<UUID>",
  "archive_sha256": "<sha256>",
  "file_count": 37810,
  "uncompressed_bytes": 2287041,
  "escaped_file_names": []
}
```

status=already_directory：已是目錄，僅返回名稱和目錄位置，不建立新備份。
unpack-mpq 若先恢復已發布的事務，則返回 status=committed 及完整轉換報告，保留備份路徑和檔名轉義對應；後續無活動事務的重複呼叫仍返回 already_directory。
恢復 status 為 no_transaction、rolled_back 或 committed。
error 包含 code、message、recovery_required；RECOVERY_REQUIRED 必須由呼叫方阻止繼續使用中間態，展示錯誤路徑。

## 中斷恢復與呼叫順序

1. Hub 或其他呼叫方檢查遊戲佔用、目標名稱與功能參數。
2. 選中壓縮源時呼叫 unpack-mpq，等待子程序退出且收到 completed。
3. 加工器成功轉換後，再呼叫現有 augment，指定新名稱和輸出父目錄。
4. 後續加工失敗時保留已轉換源和備份，重試直接加工目錄源。

加工器普通失敗會自動嘗試恢復。外部強制終止後，呼叫方必須等程序完全退出，再呼叫 recover-mpq；不能沿用已經觸發的取消訊號繼續殺恢復程序。下次 unpack-mpq 也會先恢復。

恢復會檢查日誌、實際路徑和摘要：原包未移動則保留原包；已備份但未發布則恢復原包；目錄已發布但未記完成則完整校驗後補記提交。衝突或校驗失敗保留全部材料，不覆蓋使用者改動。

跨程序鎖只協調本加工器命令。遊戲程序佔用檢查仍由 Hub 的現有管理邏輯負責；CLI 會拒絕無法獲得源寫入保護或無法重新命名的情況。不要在遊戲使用源 Mod 時執行轉換。

## 建置及驗證

Windows x64/MSVC 建置依賴 CMake；StormLib v9.40 原始碼固定在 crates/stormlib-sys/vendor，建置不下載源。執行使用者不需要 CMake 或 StormLib.dll；VC Runtime 仍按現有發行方式處理。發布時攜帶 crates/stormlib-sys/THIRD_PARTY_NOTICES.md，二進位中也嵌有該宣告，可透過 --licenses 檢視。

```powershell
cargo test mpq
cargo test
cargo build --release
```

已驗證：

- 原始 mini.mpq 的副本轉換，37810 資源、37660 零位元組檔案、2287041 位元組；與 GUI 結果按原名稱對應逐檔案 SHA-256 一致，備份摘要與原包一致。
- 同一路徑重複呼叫返回 already_directory；無事務恢復返回 no_transaction。
- 原 augment 加工產生獨立 MiniMpqTest，局內房間工具產生成功；加工後源樹與備份再次校驗不變。
- 測試注入覆蓋 extracting、prepared、backup_pending、原包移動後、publish_pending、目錄發布後、committed 各邊界；恢復冪等。
- 分別在解壓過程中和原包移動到備份後強制結束真實 CLI，再單獨執行 recover-mpq，兩種情況均成功恢復原檔案及原摘要。
- 全套測試：45 通過、7 忽略、0 失敗，包含發布後中斷重試保留備份與轉義對應的回歸；此前 Windows x64 Release 建置通過。

原始下載 MPQ 和 GUI 提取目錄均未改動。未進行遊戲內載入驗收；Hub 已接入獨立解壓入口、任務進度及中斷恢復。
