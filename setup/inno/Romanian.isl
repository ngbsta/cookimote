; *** Inno Setup version 6.1.0+ Romanian messages ***
; Translator : Alexandru Bogdan Munteanu (muntealb@gmail.com)
;
; To download user-contributed translations of this file, go to:
;   https://jrsoftware.org/files/istrans/
;
; Note: When translating this text, do not add periods (.) to the end of
; messages that didn't have them already, because on those messages Inno
; Setup adds the periods automatically (appending a period would result in
; two periods being displayed).

; *** Changed for Cookimote: formal address, today's spelling and the terms of Windows

[LangOptions]
; The following three entries are very important. Be sure to read and 
; understand the '[LangOptions] section' topic in the help file.
LanguageName=Rom<00E2>n<0103>
LanguageID=$0418
LanguageCodePage=0
; If the language you are translating to requires special font faces or
; sizes, uncomment any of the following entries and change them accordingly.
;DialogFontName=
;DialogFontSize=8
;WelcomeFontName=Verdana
;WelcomeFontSize=12
;TitleFontName=Arial
;TitleFontSize=29
;CopyrightFontName=Arial
;CopyrightFontSize=8

[Messages]

; *** Application titles
SetupAppTitle=Instalare
SetupWindowTitle=Instalare - %1
UninstallAppTitle=Dezinstalare
UninstallAppFullTitle=Dezinstalare %1

; *** Misc. common
InformationTitle=Informații
ConfirmTitle=Confirmare
ErrorTitle=Eroare

; *** SetupLdr messages
SetupLdrStartupMessage=Va fi instalat programul %1. Doriți să continuați?
LdrCannotCreateTemp=Nu se poate crea un fișier temporar. Instalarea a fost oprită
LdrCannotExecTemp=Nu se poate executa un fișier din folderul temporar. Instalarea a fost oprită
HelpTextNote=

; *** Startup error messages
LastErrorMessage=%1.%n%nEroarea %2: %3
SetupFileMissing=Fișierul %1 lipsește din folderul de instalare. Corectați problema sau folosiți o altă copie a programului.
SetupFileCorrupt=Fișierele de instalare sunt deteriorate. Folosiți o altă copie a programului.
SetupFileCorruptOrWrongVer=Fișierele de instalare sunt deteriorate sau incompatibile cu această versiune a programului de instalare. Remediați problema sau folosiți o altă copie a programului.
InvalidParameter=Un parametru invalid a fost trecut către linia de comandă:%n%n%1
SetupAlreadyRunning=Instalarea rulează deja.
WindowsVersionNotSupported=Acest program nu suportă versiunea de Windows care rulează pe calculatorul dvs.
WindowsServicePackRequired=Acest program necesită %1 Service Pack %2 sau mai nou.
NotOnThisPlatform=Acest program nu va rula pe %1.
OnlyOnThisPlatform=Acest program trebuie să ruleze pe %1.
OnlyOnTheseArchitectures=Acest program poate fi instalat doar pe versiuni de Windows proiectate pentru următoarele arhitecturi de procesor:%n%n%1
WinVersionTooLowError=Acest program necesită %1 versiunea %2 sau mai nouă.
WinVersionTooHighError=Acest program nu poate fi instalat pe %1 versiunea %2 sau mai nouă.
AdminPrivilegesRequired=Trebuie să fiți logat ca Administrator pentru instalarea acestui program.
PowerUserPrivilegesRequired=Trebuie să fiți logat ca Administrator sau ca Membru al Grupului de Utilizatori Pricepuți ("Power Users") pentru a instala acest program.
SetupAppRunningError=Instalatorul a detectat că %1 rulează în acest moment.%n%nÎnchideți toate instanțele programului respectiv, apoi faceți clic pe OK pentru a continua sau pe Anulare pentru a abandona instalarea.
UninstallAppRunningError=Dezinstalatorul a detectat că %1 rulează în acest moment.%n%nÎnchideți toate instanțele programului respectiv, apoi faceți clic pe OK pentru a continua sau pe Anulare pentru a abandona dezinstalarea.

; *** Startup questions
PrivilegesRequiredOverrideTitle=Selectați modul de Instalare al Instalatorului
PrivilegesRequiredOverrideInstruction=Selectați modul de instalare
PrivilegesRequiredOverrideText1=%1 poate fi instalat pentru toți utilizatorii (necesită calitatea de administrator), sau doar pentru dvs.
PrivilegesRequiredOverrideText2=%1 poate fi instalat doar pentru dvs., sau pentru toți utilizatorii (necesită calitatea de administrator).
PrivilegesRequiredOverrideAllUsers=Instalați pentru toți utiliz&atorii
PrivilegesRequiredOverrideAllUsersRecommended=Instalați pentru toți utiliz&atorii (recomandat)
PrivilegesRequiredOverrideCurrentUser=Instalați doar pentru &mine
PrivilegesRequiredOverrideCurrentUserRecommended=Instalați doar pentru &mine (recomandat)

; *** Misc. errors
ErrorCreatingDir=Instalatorul nu a putut crea folderul "%1"
ErrorTooManyFilesInDir=Nu pot crea un fișier în folderul "%1" din cauză că are deja prea multe fișiere

; *** Setup common messages
ExitSetupTitle=Abandonarea Instalării
ExitSetupMessage=Instalarea nu este terminată. Dacă o abandonați acum, programul nu va fi instalat.%n%nPuteți rula Instalatorul din nou altă dată pentru a termina instalarea.%n%nAbandonați instalarea?
AboutSetupMenuItem=&Despre Instalator...
AboutSetupTitle=Despre Instalator
AboutSetupMessage=%1 versiunea %2%n%3%n%n%1 sit:%n%4
AboutSetupNote=
TranslatorNote=

; *** Buttons
ButtonBack=< Îna&poi
ButtonNext=&Continuare >
ButtonInstall=&Instalare
ButtonOK=OK
ButtonCancel=Anulare
ButtonYes=&Da
ButtonYesToAll=Da la &toate
ButtonNo=&Nu
ButtonNoToAll=N&u la toate
ButtonFinish=&Finalizare
ButtonBrowse=&Răsfoire...
ButtonWizardBrowse=&Răsfoire...
ButtonNewFolder=Creare &folder nou

; *** "Select Language" dialog messages
SelectLanguageTitle=Selectarea limbii de instalare
SelectLanguageLabel=Selectați limba folosită în timpul instalării.

; *** Common wizard text
ClickNext=Faceți clic pe Continuare pentru a continua sau pe Anulare pentru a ieși din instalare.
BeveledLabel=
BrowseDialogTitle=Explorare după Folder
BrowseDialogLabel=Selectați un folder din lista de mai jos, apoi faceți clic pe OK.
NewFolderName=Folder Nou

; *** "Welcome" wizard page
WelcomeLabel1=Bun venit la instalarea [name]
WelcomeLabel2=Programul [name/ver] va fi instalat pe calculator.%n%nEste recomandat să închideți toate celelalte aplicații înainte de a continua.

; *** "Password" wizard page
WizardPassword=Parolă
PasswordLabel1=Această instalare este protejată prin parolă.
PasswordLabel3=Completați parola, apoi faceți clic pe Continuare pentru a merge mai departe. Tipul literelor din parolă (Majuscule/minuscule) este luat în considerare.
PasswordEditLabel=&Parolă:
IncorrectPassword=Parola pe care ați introdus-o nu este corectă. Încercați din nou.

; *** "License Agreement" wizard page
WizardLicense=Acord de Licențiere
LicenseLabel=Citiți informațiile următoare înainte de a continua, sunt importante.
LicenseLabel3=Citiți următorul Acord de Licențiere. Trebuie să acceptați termenii acestui acord înainte de a continua instalarea.
LicenseAccepted=&Accept licența
LicenseNotAccepted=&Nu accept licența

; *** "Information" wizard pages
WizardInfoBefore=Informații
InfoBeforeLabel=Citiți informațiile următoare înainte de a continua, sunt importante.
InfoBeforeClickLabel=Când sunteți gata de a trece la Instalare, faceți clic pe Continuare.
WizardInfoAfter=Informații
InfoAfterLabel=Citiți informațiile următoare înainte de a continua, sunt importante.
InfoAfterClickLabel=Când sunteți gata de a trece la Instalare, faceți clic pe Continuare.

; *** "User Information" wizard page
WizardUserInfo=Informații despre Utilizator
UserInfoDesc=Completați informațiile cerute.
UserInfoName=&Utilizator:
UserInfoOrg=&Organizație:
UserInfoSerial=Număr de &Serie:
UserInfoNameRequired=Trebuie să introduceți un nume.

; *** "Select Destination Location" wizard page
WizardSelectDir=Selectarea locului de instalare
SelectDirDesc=Unde doriți să instalați [name]?
SelectDirLabel3=[name] va fi instalat în folderul de mai jos.
SelectDirBrowseLabel=Pentru a avansa cu instalarea, faceți clic pe Continuare. Dacă doriți să selectați un alt folder, faceți clic pe Răsfoire.
DiskSpaceGBLabel=Este necesar un spațiu liber de stocare de cel puțin [gb] GB.
DiskSpaceMBLabel=Este necesar un spațiu liber de stocare de cel puțin [mb] MB.
CannotInstallToNetworkDrive=Instalatorul nu poate realiza instalarea pe un dispozitiv de rețea.
CannotInstallToUNCPath=Instalatorul nu poate realiza instalarea pe o cale în format UNC.
InvalidPath=Trebuie să introduceți o cale completă, inclusiv litera dispozitivului; de exemplu:%n%nC:\APP%n%nsau o cale UNC de forma:%n%n\\server\share
InvalidDrive=Dispozitivul sau partajul UNC pe care l-ați selectat nu există sau nu este accesibil. Selectați altul.
DiskSpaceWarningTitle=Spațiu de Stocare Insuficient
DiskSpaceWarning=Instalarea necesită cel puțin %1 KB de spațiu de stocare liber, dar dispozitivul selectat are doar %2 KB liberi.%n%nDoriți să continuați oricum?
DirNameTooLong=Numele folderului sau al căii este prea lung.
InvalidDirName=Numele folderului nu este valid.
BadDirName32=Numele folderelor nu pot include niciunul dintre caracterele următoare:%n%n%1
DirExistsTitle=Folderul Există
DirExists=Folderul:%n%n%1%n%nexistă deja. Doriți totuși să instalați în acel folder?
DirDoesntExistTitle=Folderul Nu Există
DirDoesntExist=Folderul:%n%n%1%n%nnu există. Doriți să fie creat?

; *** "Select Components" wizard page
WizardSelectComponents=Selectarea Componentelor
SelectComponentsDesc=Care dintre componente trebuie instalate?
SelectComponentsLabel2=Selectați componentele de instalat; deselectați componentele care nu trebuie instalate. Faceți clic pe Continuare pentru a merge mai departe.
FullInstallation=Instalare Completă
; if possible don't translate 'Compact' as 'Minimal' (I mean 'Minimal' in your language)
CompactInstallation=Instalare Compactă
CustomInstallation=Instalare Personalizată
NoUninstallWarningTitle=Componentele Există
NoUninstallWarning=Instalatorul a detectat că următoarele componente sunt deja instalate pe calculator:%n%n%1%n%nDeselectarea lor nu le va dezinstala.%n%nDoriți să continuați oricum?
ComponentSize1=%1 KB
ComponentSize2=%1 MB
ComponentsDiskSpaceGBLabel=Selecția curentă necesită cel puțin [gb] GB spațiu de stocare.
ComponentsDiskSpaceMBLabel=Selecția curentă necesită cel puțin [mb] MB spațiu de stocare.

; *** "Select Additional Tasks" wizard page
WizardSelectTasks=Selectarea activităților suplimentare
SelectTasksDesc=Ce activități suplimentare trebuie efectuate?
SelectTasksLabel2=Selectați activitățile suplimentare care trebuie efectuate în timpul instalării [name], apoi faceți clic pe Continuare.

; *** "Select Start Menu Folder" wizard page
WizardSelectProgramGroup=Selectarea Folderului din Meniul de Start
SelectStartMenuFolderDesc=Unde trebuie să fie plasate scurtăturile programului?
SelectStartMenuFolderLabel3=Scurtăturile vor fi plasate în folderul specificat mai jos al Meniului de Start.
SelectStartMenuFolderBrowseLabel=Pentru a avansa cu instalarea, faceți clic pe Continuare. Dacă doriți să selectați un alt folder, faceți clic pe Răsfoire.
MustEnterGroupName=Trebuie să introduceți numele folderului.
GroupNameTooLong=Numele folderului sau al căii este prea lung.
InvalidGroupName=Numele folderului nu este valid.
BadGroupName=Numele folderului nu poate include niciunul dintre caracterele următoare:%n%n%1
NoProgramGroupCheck2=Nu crea un &folder în Meniul de Start

; *** "Ready to Install" wizard page
WizardReady=Pregătit pentru instalare
ReadyLabel1=Totul este pregătit pentru instalarea [name] pe computer.
ReadyLabel2a=Faceți clic pe Instalare pentru a continua cu instalarea, sau faceți clic pe Înapoi dacă doriți să revedeți sau să schimbați setările.
ReadyLabel2b=Faceți clic pe Instalare pentru a continua cu instalarea.
ReadyMemoUserInfo=Info Utilizator:
ReadyMemoDir=Locul de instalare:
ReadyMemoType=Tip de Instalare:
ReadyMemoComponents=Componente Selectate:
ReadyMemoGroup=Folderul Meniului de Start:
ReadyMemoTasks=Activități suplimentare:

; *** TDownloadWizardPage wizard page and DownloadTemporaryFile
ButtonStopDownload=O&prește descărcarea
StopDownload=Sigur doriți să opriți descărcarea?
ErrorDownloadAborted=Descărcare abandonată
ErrorDownloadFailed=Descărcare eșuată: %1 %2
ErrorDownloadSizeFailed=Obținerea mărimii a eșuat: %1 %2
ErrorProgress=Progres nevalid: %1 of %2
ErrorFileSize=Dimensiune de fișier nevalidă: așteptată %1, găsită %2

; *** "Preparing to Install" wizard page
WizardPreparing=Pregătire pentru Instalare
PreparingDesc=Instalatorul pregătește instalarea [name] pe calculator.
PreviousInstallNotCompleted=Instalarea/dezinstalarea anterioară a unui program nu a fost terminată. Va trebui să reporniți calculatorul pentru a termina operația precedentă.%n%nDupă repornirea calculatorului, rulați Instalatorul din nou pentru a realiza instalarea [name].
CannotContinue=Instalarea nu poate continua. Faceți clic pe Anulare pentru a o închide.
ApplicationsFound=Aplicațiile următoare folosesc fișiere care trebuie actualizate de către Instalator. Este recomandat să permiteți Instalatorului să închidă automat aplicațiile respective.
ApplicationsFound2=Aplicațiile următoare folosesc fișiere care trebuie actualizate de către Instalator. Este recomandat să permiteți Instalatorului să închidă automat aplicațiile respective. După ce instalarea e terminată, Instalatorul va încerca să repornească aplicațiile.
CloseApplications=Închideți &automat aplicațiile
DontCloseApplications=Nu închi&deți aplicațiile
ErrorCloseApplications=Instalatorul nu a putut închide automat toate aplicațiile. Înainte de a continua, e recomandat să închideți manual toate aplicațiile care folosesc fișiere ce trebuie actualizate de Instalator.
PrepareToInstallNeedsRestart=Instalatorul trebuie să repornească calculatorul. După repornire, rulați Instalatorul din nou pentru a termina instalarea [name].%n%nDoriți să reporniți acum?

; *** "Installing" wizard page
WizardInstalling=Instalare în curs
InstallingLabel=Așteptați până când [name] este instalat pe computer.

; *** "Setup Completed" wizard page
FinishedHeadingLabel=Finalizarea Instalării [name]
FinishedLabelNoIcons=Instalarea [name] pe computer s-a încheiat.
FinishedLabel=Instalarea [name] pe computer s-a încheiat. Aplicația poate fi pornită de la comenzile rapide instalate.
ClickFinish=Faceți clic pe Finalizare pentru a ieși.
FinishedRestartLabel=Pentru a termina instalarea [name], trebuie repornit calculatorul. Doriți să fie repornit acum?
FinishedRestartMessage=Pentru a termina instalarea [name], trebuie repornit calculatorul.%n%nDoriți să fie repornit acum?
ShowReadmeCheck=Da, vreau să văd fișierul de informare (README)
YesRadio=&Da, repornește calculatorul acum
NoRadio=&Nu, voi reporni eu calculatorul mai târziu
; used for example as 'Run MyProg.exe'
RunEntryExec=Rulați %1
; used for example as 'View Readme.txt'
RunEntryShellExec=Vizualizați %1

; *** "Setup Needs the Next Disk" stuff
ChangeDiskTitle=Instalatorul Necesită Discul Următor
SelectDiskLabel2=Introduceți Discul %1 și faceți clic pe OK.%n%nDacă fișierele de pe acest disc pot fi găsite într-un alt folder decât cel afișat mai jos, introduceți calea corectă sau faceți clic pe Răsfoire.
PathLabel=&Cale:
FileNotInDir2=Fișierul "%1" nu poate fi găsit în "%2". Introduceți discul corect sau selectați alt folder.
SelectDirectoryLabel=Specificați locul discului următor.

; *** Installation phase messages
SetupAborted=Instalarea nu a fost terminată.%n%nCorectați problema și apoi rulați Instalarea din nou.
AbortRetryIgnoreSelectAction=Selectați acțiunea
AbortRetryIgnoreRetry=Încercați din &nou
AbortRetryIgnoreIgnore=&Ignorați eroarea și continuați
AbortRetryIgnoreCancel=Anulați instalarea

; *** Installation status messages
StatusClosingApplications=Închid aplicațiile...
StatusCreateDirs=Creez folderele...
StatusExtractFiles=Extrag fișierele...
StatusCreateIcons=Creez scurtăturile...
StatusCreateIniEntries=Creez intrările INI...
StatusCreateRegistryEntries=Creez intrările în registru...
StatusRegisterFiles=Înregistrez fișierele...
StatusSavingUninstall=Salvez informațiile de dezinstalare...
StatusRunProgram=Finalizez instalarea...
StatusRestartingApplications=Repornesc aplicațiile...
StatusRollback=Reîntorc la starea inițială, prin anularea modificărilor făcute...

; *** Misc. errors
ErrorInternal2=Eroare Internă: %1
ErrorFunctionFailedNoCode=%1 a eșuat
ErrorFunctionFailed=%1 a eșuat; cod %2
ErrorFunctionFailedWithMessage=%1 a eșuat; cod %2.%n%3
ErrorExecutingProgram=Nu pot executa fișierul:%n%1

; *** Registry errors
ErrorRegOpenKey=Eroare la deschiderea cheii de registru:%n%1\%2
ErrorRegCreateKey=Eroare la crearea cheii de registru:%n%1\%2
ErrorRegWriteKey=Eroare la scrierea în cheia de registru:%n%1\%2

; *** INI errors
ErrorIniEntry=Eroare la crearea intrării INI în fișierul "%1".

; *** Fișiere copying errors
FileAbortRetryIgnoreSkipNotRecommended=&Omiteți acest fișier (nerecomandat)
FileAbortRetryIgnoreIgnoreNotRecommended=&Ignorați eroarea și continuați (nerecomandat)
SourceIsCorrupted=Fișierul sursă este deteriorat
SourceDoesntExist=Fișierul sursă "%1" nu există
ExistingFileReadOnly2=Fișierul existent nu poate fi înlocuit, deoarece este marcat doar pentru citire.
ExistingFileReadOnlyRetry=Elimi&nați atributul doar pentru citire și încercați din nou
ExistingFileReadOnlyKeepExisting=&Păstrați fișierul existent
ErrorReadingExistingDest=A apărut o eroare la citirea fișierului existent:
FileExistsSelectAction=Selectați acțiunea
FileExists2=Fișierul există deja.
FileExistsOverwriteExisting=&Suprascrieți fișierul existent
FileExistsKeepExisting=&Păstrați fișierul existent
FileExistsOverwriteOrKeepAll=&Procedați la fel pentru conflictele următoare
ExistingFileNewerSelectAction=Selectați acțiunea
ExistingFileNewer2=Fișierul existent este mai nou decât cel care urmează să fie instalat.
ExistingFileNewerOverwriteExisting=&Suprascrieți fișierul existent
ExistingFileNewerKeepExisting=&Păstrați fișierul existent (recomandat)
ExistingFileNewerOverwriteOrKeepAll=&Procedați la fel pentru conflictele următoare
ErrorChangingAttr=A apărut o eroare la modificarea atributelor fișierului existent:
ErrorCreatingTemp=A apărut o eroare în timpul creării fișierului în folderul de destinație:
ErrorReadingSource=A apărut o eroare în timpul citirii fișierului sursă:
ErrorCopying=A apărut o eroare în timpul copierii fișierului:
ErrorReplacingExistingFile=A apărut o eroare la înlocuirea fișierului existent:
ErrorRestartReplace=Repornirea/Înlocuirea a eșuat:
ErrorRenamingTemp=A apărut o eroare în timpul renumirii unui fișier din folderul de destinație:
ErrorRegisterServer=Nu pot înregistra DLL/OCX: %1
ErrorRegSvr32Failed=RegSvr32 a eșuat, avînd codul de ieșire %1
ErrorRegisterTypeLib=Nu pot înregistra biblioteca de tipuri: %1

; *** Uninstall display name markings
; used for example as 'My Program (32-bit)'
UninstallDisplayNameMark=%1 (%2)
; used for example as 'My Program (32-bit, All users)'
UninstallDisplayNameMarks=%1 (%2, %3)
UninstallDisplayNameMark32Bit=32-biți
UninstallDisplayNameMark64Bit=64-biți
UninstallDisplayNameMarkAllUsers=Toți utilizatorii
UninstallDisplayNameMarkCurrentUser=Utilizatorul curent

; *** Post-installation errors
ErrorOpeningReadme=A apărut o eroare la deschiderea fișierului de informare (README).
ErrorRestartingComputer=Instalatorul nu a putut reporni calculatorul. Va trebui să îl reporniți manual.

; *** Uninstaller messages
UninstallNotFound=Fișierul "%1" nu există. Dezinstalarea nu poate fi făcută.
UninstallOpenError=Fișierul "%1" nu poate fi deschis. Dezinstalarea nu poate fi făcută
UninstallUnsupportedVer=Fișierul "%1" ce conține jurnalul de dezinstalare este într-un format nerecunoscut de această versiune a dezinstalatorului. Dezinstalarea nu poate fi făcută
UninstallUnknownEntry=A fost întâlnită o intrare necunoscută (%1) în jurnalul de dezinstalare
ConfirmUninstall=Sigur doriți să eliminați complet %1 și toate componentele sale?
UninstallOnlyOnWin64=Această instalare poate fi dezinstalată doar pe un sistem Windows 64-biți.
OnlyAdminCanUninstall=Această instalare poate fi dezinstalată doar de către un utilizator cu drepturi de Administrator.
UninstallStatusLabel=Așteptați până când %1 este eliminat de pe computer.
UninstalledAll=%1 a fost eliminat de pe computer.
UninstalledMost=Dezinstalarea %1 s-a încheiat.%n%nUnele elemente nu au putut fi eliminate. Acestea pot fi eliminate manual.
UninstalledAndNeedsRestart=Pentru a termina dezinstalarea %1, calculatorul trebuie repornit.%n%nDoriți să fie repornit acum?
UninstallDataCorrupted=Fișierul "%1" este deteriorat. Dezinstalarea nu poate fi făcută

; *** Uninstallation phase messages
ConfirmDeleteSharedFileTitle=Ștergeți fișierul partajat?
ConfirmDeleteSharedFile2=Sistemul indică faptul că următorul fișier partajat nu mai este folosit de niciun program. Doriți ca acest fișier partajat să fie șters?%n%nDacă există totuși programe care îl folosesc, acestea ar putea să nu mai funcționeze corect după ștergere. Dacă nu sunteți sigur, alegeți Nu. Păstrarea fișierului în sistem nu produce nicio problemă.
SharedFileNameLabel=Nume Fișier:
SharedFileLocationLabel=Loc:
WizardUninstalling=Starea Dezinstalării
StatusUninstalling=Dezinstalez %1...

; *** Shutdown block reasons
ShutdownBlockReasonInstallingApp=Instalez %1.
ShutdownBlockReasonUninstallingApp=Dezinstalez %1.

; The custom messages below aren't used by Setup itself, but if you make
; use of them in your scripts, you'll want to translate them.

; *** Added for Cookimote: messages of Inno Setup 6.7 that this translation did not have
DownloadingLabel2=Se descarcă fișierele...
ExtractingLabel=Se extrag fișierele...
ButtonStopExtraction=&Oprire extragere
StopExtraction=Sigur doriți să opriți extragerea?
ErrorExtractionAborted=Extragere anulată
ErrorExtractionFailed=Extragerea a eșuat: %1
ArchiveIncorrectPassword=Parola este incorectă
ArchiveIsCorrupted=Arhiva este deteriorată
ArchiveUnsupportedFormat=Formatul arhivei nu este acceptat
RetryCancelSelectAction=Selectați acțiunea
RetryCancelRetry=Încercați din &nou
RetryCancelCancel=Anulare
StatusDownloadFiles=Se descarcă fișierele...
SourceVerificationFailed=Verificarea fișierului sursă a eșuat: %1
VerificationSignatureDoesntExist=Fișierul de semnătură „%1” nu există
VerificationSignatureInvalid=Fișierul de semnătură „%1” nu este valid
VerificationKeyNotFound=Fișierul de semnătură „%1” folosește o cheie necunoscută
VerificationFileNameIncorrect=Numele fișierului este incorect
VerificationFileTagIncorrect=Eticheta fișierului este incorectă
VerificationFileSizeIncorrect=Dimensiunea fișierului este incorectă
VerificationFileHashIncorrect=Suma de control a fișierului este incorectă
ErrorDownloading=A apărut o eroare la descărcarea unui fișier:
ErrorExtracting=A apărut o eroare la extragerea unei arhive:

[CustomMessages]

NameAndVersion=%1 versiunea %2
AdditionalIcons=Scurtături suplimentare:
CreateDesktopIcon=Creați o comandă rapidă pe &desktop
CreateQuickLaunchIcon=Creați o scurtătură în Bara de &Lansare Rapidă ("Quick Launch")
ProgramOnTheWeb=%1 pe internet
UninstallProgram=Dezinstalați %1
LaunchProgram=Porniți %1
AssocFileExtension=&Asociază %1 cu extensia de fișiere %2
AssocingFileExtension=Asociez %1 cu extensia de fișiere %2...
AutoStartProgramGroupDescription=Pornire:
AutoStartProgram=Pornește automat %1
AddonHostProgramNotFound=%1 nu poate fi găsit în folderul selectat.%n%nDoriți să continuați oricum?
