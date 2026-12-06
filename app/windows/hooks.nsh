; このファイルは UTF-8（BOM つき）で保存する。BOM がないと、NSIS が日本語のキーの名前を読み違える
;
; 0.12 までは、アプリの名前（productName）が「デドロ字幕」だった。インストーラーは、入れる場所と
; アンインストールの登録を名前から決めるので、名前を変えた版を入れると、前の版が別に残る。
; 入れる前に、前の名前の版をアンインストールする。設定と統計は、アプリの識別子の場所にあり、消えない
; （アンインストーラーがデータを消すのは /DELETEAPPDATA を付けたときだけ）
!macro NSIS_HOOK_PREINSTALL
  ReadRegStr $R0 SHCTX "Software\Microsoft\Windows\CurrentVersion\Uninstall\デドロ字幕" "UninstallString"
  ${If} $R0 != ""
    ; 値は "C:\...\uninstall.exe" と引用符つき。外して、入っているフォルダを得る
    StrCpy $R1 $R0 1
    ${If} $R1 == '"'
      StrCpy $R0 $R0 "" 1
      StrCpy $R0 $R0 -1
    ${EndIf}
    ${GetParent} $R0 $R1
    ${If} ${FileExists} "$R0"
      ; _?= を付けると、アンインストーラーは自分を写さずにその場で動き、終わるまで待てる。
      ; 自分自身は消せないので、あとで消す
      ExecWait '"$R0" /S _?=$R1'
      Delete "$R0"
      RMDir "$R1"
    ${EndIf}
  ${EndIf}
!macroend
