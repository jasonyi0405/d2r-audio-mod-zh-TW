# StormLib 技術驗證

這是獨立的 Windows x64 技術驗證工具，尚未接入加工器 CLI 或 D2rHub。
只寫入新建測試目錄；不會原位轉換 Mod，不修改可選輸入目錄。
測試提取器只接受已知輸入清單中的路徑，不是可直接處理任意第三方包的生產解壓器。

## 執行

需要 Git、CMake、Visual Studio 2022 C++ 工具鏈和 Rust MSVC 工具鏈。

```powershell
# 在 d2r-audio-mod 儲存庫根目錄執行
./examples/stormlib-probe/run.ps1

# 可選：唯讀打包現有目錄，再提取到新測試目錄並逐位元組比較
./examples/stormlib-probe/run.ps1 -SourceDirectory 'C:\Diablo II Resurrected\mods\NullHub\NullHub.mpq'
```

指令碼將官方 v9.40 拉到 target 內的唯一目錄並校驗提交
`6bb1882bd00ddbc3729cac5dac0fda81a61e5514`。
隨後靜態建置 StormLib、執行 C++ 往返測試、編譯執行 Rust FFI 測試。
所有本機寫入保留以便檢查，不自動刪除測試資料；指定 WorkDirectory 時也必須是尚不存在的目錄。

## 2026-09-28 驗證結果

- StormLib v9.40、MSVC 19.44、Windows SDK 10.0.26100.0、CMake 4.3.2。
- Windows x64 Release 靜態庫建置通過：BUILD_SHARED_LIBS=OFF、STORM_UNICODE=ON、STORM_USE_BUNDLED_LIBRARIES=ON。
- 中文及空格目錄、中文 MPQ 檔名通過。
- Zlib 包：4 檔案、165579 位元組，往返逐位元組相同。
- Bzip2 + MPQ 加密條目：相同的 4 檔案全部通過，覆蓋空檔案、多扇區重複文字和二進位內容。
- 無 listfile 包：4 個條目均列舉為 FileXXXXXXXX.xxx，原始路徑無法從此列舉恢復；生產轉換必須拒絕這種未解析狀態。
- 本機 NullHub 目錄重新打包：21270 檔案、78907956 位元組，解壓後全部與唯讀源目錄逐位元組一致。
- Rust extern "system" 呼叫唯讀開啟、讀取及關閉成功，modinfo.json 位元組完全相同。
- dumpbin 檢查 Rust 測試程式不依賴 StormLib.dll；仍依賴系統 DLL 和 VC Runtime，不能宣稱完全無執行庫依賴。

實測修正：

1. SFileCreateArchive 會強制啟用 listfile；缺失清單的測試必須用 SFileCreateArchive2，將 dwFileFlags1 置 0。
2. 深層資源輸出會超過傳統 MAX_PATH。提取及後續讀取校驗均需使用 Windows 擴充長度路徑，不能只修提取函式。
3. Rust 連結需要顯式新增 user32；否則 wsprintfW 出現 LNK2019。StormLib 內部還引入 WININET，已在程式依賴中確認。
4. CMake 未找到系統 ZLIB/BZip2 不導致失敗，已顯式使用原始碼內建依賴。

## 尚未覆蓋

首次掃描本機 C: 與 D: 兩處遊戲 mods 未找到單檔案 MPQ；NullHub 測試是目錄重新打包。隨後使用者提供的原始 mini.mpq 已完成下述真實樣本對比。
本工具未實現生產所需的完整條目覆蓋證明、locale/alias 處理、惡意路徑全面驗證、備份替換事務、故障恢復及 Hub 排程。
未改動遊戲檔案，沒有執行遊戲內執行驗證。後續正式接入前需要原始 MPQ 樣本與上述測試。

## 使用者原始 mini.mpq 驗證（2026-09-28）

輸入：`C:\Users\郭佳燚\Downloads\mini一鍵退出\mini一鍵退出\mini.mpq`。
參考：`C:\Users\郭佳燚\Downloads\MPQEditor\Work`。
輸出：`D:\pro\d2r-audio-mod\target\mini-original-mpq-compare-v2\mini\mini.mpq`。
逐檔案摘要報告：`target/mini-original-mpq-compare-v2/comparison.json`。

- 原包 2819954 位元組；讀前與讀後 SHA-256 相同：`672b13c63a0a01813345c21f25600aea1c474245df8e2ebc13cffaf703b4e9b9`。
- 37811 檔案、5272788 位元組，與 MPQEditor 參考逐位元組及獨立 SHA-256 對比一致；missing/extra/changed 均為空。
- 其中 37660 個零位元組檔案，必須保留，不能作為空內容最佳化掉。
- 對比包含 `(listfile)`（2985747 位元組）；扣除該內部清單後為 37810 個資源檔案、2287041 位元組。
- modinfo.json 內 name=mini、savepath=mini/；輸出按 `mini/mini.mpq/data` 層級產生。
- StormLib 唯讀開啟原包，未使用參考目錄的 listfile 補充檔名；參考目錄僅用於輸出路徑白名單及內容比較。

發現一個名稱編碼差異：包內 `mainmenupanelhd-` 後的位元組為 `CE DE BF EC BD A8 B7 BF`，不是有效 UTF-8；GUI 輸出為 `mainmenupanelhd-%CE%DE%BFì%BD¨%B7%BF.json`。
對比工具透過反向解碼 GUI 名稱的 %XX 與 Latin-1 字元，並與 MPQ 原始名稱位元組精確匹配，建立唯一對應；沒有猜測替換中文。這一項也通過內容校驗。
該適配僅用於 GUI 對比，依賴參考名稱，不代表生產轉換已解決名稱編碼策略。正式轉換必須明確非 UTF-8 名稱的處理及碰撞規則，並驗證遊戲行為；不能把「與 GUI 一致」直接等同於「遊戲載入完全等價」。

建置後新增呼叫方式（輸出目錄必須尚不存在）：

```powershell
stormlib-probe.exe --compare '<原始MPQ>' '<GUI提取目錄>' '<新輸出目錄>'
python examples/stormlib-probe/compare_trees.py '<GUI提取目錄>' '<新輸出目錄>' --archive '<原始MPQ>' --report '<新報告.json>'
```
