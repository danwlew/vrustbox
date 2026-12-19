# vrustbox: analiza migracji do Rusta

Stan na 2026-12-20. Wersja robocza do dyskusji; szacunki czasu i etatów to oceny eksperckie, nie pomiary.

## Podsumowanie

Rekomendacja: nie przepisywać całości, tylko wymieniać na Rusta moduły ring-3, które parsują dane od gościa lub z plików — to ok. 200–250 tys. linii z ~10 mln, a dokładnie tam trafia większość ostatnich poprawek bezpieczeństwa.

vrustbox to lustrzane repozytorium VirtualBox 7.2 (gałąź trunk, ostatni commit 2026-12-15). Rdzeń hypervisora (VMM, IEM, sterowniki ring-0), GUI w Qt, API Main (XPCOM/COM) i firmware EDK2 zostają w C/C++: koszt przepisania jest ogromny, a zysk mały lub żaden.

Najlepszy pilot to usługi HGCM (Shared Folders, Shared Clipboard, DnD, Guest Properties): ładowane jako osobne biblioteki przez stabilne C-ABI `VBoxHGCMSvcLoad`, w całości w ring-3, razem ok. 32 tys. linii i najwięcej commitów „more parameter validation” w historii.

Zasoby i cykl życia: hosty Windows i Linux x86-64, tech preview z nowym brandingiem w kwietniu 2027, potem wydania co pół roku (kwiecień, październik) z kwartalnymi hotfixami. Minimum to 4,5 etatu, pełna migracja wymaga 7,25; wszystkie terminy zależą od skompletowania zespołu.

## Stan projektu

Repozytorium ma 66 tys. plików: 19,3 tys. `.h`, 13,2 tys. `.c`, 4,3 tys. `.cpp`, 1,1 tys. `.asm`. Jedyny kod w Ruście to vendorowany `rusticl` z Mesy w Guest Additions; kBuild nie ma żadnego wsparcia dla cargo/rustc.

Własny kod pod `src/VBox` (linie C/C++/asm, bez Mesy):

| Podsystem | Linie | Uwagi |
| --- | --- | --- |
| Devices | 4,5 mln | w tym EFI/EDK2 3,05 mln, PC (BIOS, ACPI, iPXE) 0,63 mln, Graphics 0,40 mln |
| Additions | 2,5 mln | sterowniki gościa, VBoxService, VBoxClient |
| VMM | 0,98 mln | VMMAll/IEM 0,63 mln, R3 0,20 mln, R0 0,04 mln |
| Runtime (IPRT) | 0,73 mln | w tym parsery FS/archiwów (ISO, FAT, NTFS, ext, XFS, tar, xar) |
| Frontends | 0,40 mln | Qt GUI, VBoxManage |
| Main | 0,36 mln | API XPCOM/COM, Settings.cpp 10,6 tys. |
| HostDrivers | 0,12 mln | vboxdrv, sieć, USB — kod jądra |
| Storage | 69 tys. | backendy VMDK, VHDX, VDI, QCOW, DMG, iSCSI |
| RDP (VRDE) | 68 tys. | serwer RDP, sieciowy |
| HostServices | 32 tys. | HGCM: SharedFolders 10 tys., Clipboard 9 tys. |
| NetworkServices | 23 tys. | Dhcpd 9 tys., NAT 4 tys. |

Ostatnie ~650 commitów (czerwiec–grudzień 2026) pokazuje, gdzie powstają błędy pamięciowe. Wśród poprawek typu check/bounds/validation dominują:

- ładowanie saved state (SSM): UART, VMSVGA, HM/TPR, VBVA, Shared Clipboard,
- parsery obrazów dysków: VHDX (dwukrotnie), VDI, VMDK, tablica GPT,
- usługi HGCM: Shared Clipboard (67 commitów w obszarze), Shared Folders, DnD, HostChannel,
- emulowane urządzenia: VGA/SVGA3d (granice framebuffera), LsiLogic, XHCI/VUSB, VirtIO-SCSI,
- wejścia sieciowe: RDP (konwersje stringów, TLS), NAT/TFTP, import OVA, archiwum NVRAM (tar).

Każda z tych kategorii to kod ring-3 przetwarzający dane kontrolowane przez gościa lub plik — tu Rust eliminuje całe klasy błędów (out-of-bounds, use-after-free, overflow przy obliczaniu rozmiaru).

## Mapa podsystemów

Rust ma sens tam, gdzie spotykają się trzy warunki: kod działa w ring-3, przetwarza nieufne dane i ma wąski interfejs do reszty. Tabela posortowana od najlepszego stosunku zysku do kosztu.

| Obszar | Linie | Werdykt | Uzasadnienie |
| --- | --- | --- | --- |
| HostServices (HGCM): SharedFolders, SharedClipboard, DnD, GuestProperties, GuestControl | 32 tys. | Tak, pilot | Osobne biblioteki ładowane przez `VBoxHGCMSvcLoad`; wejście w całości od gościa; najwięcej poprawek walidacji. Rust jako `cdylib` z tą samą tablicą funkcji. |
| Dhcpd, NAT (warstwa VBox) | 13 tys. | Tak | Samodzielny proces sieciowy; parsery pakietów DHCP/DNS. libslirp zostaje (upstream w C). |
| Backendy obrazów dysków: VHDX, VMDK, QCOW, QED, VDI, VHD, DMG, Parallels, CUE | 31 tys. | Tak | Plugin `VDIMAGEBACKEND` (42 callbacki); parsery plików dostarczanych przez użytkownika, w tym z pobranych OVA. `VD.cpp` (9,7 tys.) zostaje w C++. |
| Warstwa ładowania saved state (SSM) | do wydzielenia | Tak, jako biblioteka | Bezpieczny czytnik SSM z jawną walidacją rozmiarów/indeksów, wołany z urządzeń w C++; nie wymaga przepisywania urządzeń. |
| Parsery FS/archiwów w IPRT: isovfs, udf, fatvfs, ntfsvfs, extvfs, xfsvfs, tar/xar, dvm (GPT/MBR) | ok. 40 tys. | Tak, etapami | Czyste parsery za interfejsem VFS; używane m.in. przy imporcie OVA, NVRAM i ISO. Rust-owe crate’y (np. `gpt`, `tar`) jako punkt wyjścia. |
| Import OVA/OVF, archiwum NVRAM | 10 tys. | Częściowo | Parsowanie XML/manifestu i tar do Rusta; logika Main (COM) zostaje w C++. |
| Serwer RDP/VRDE | 68 tys. | Później | Sieciowy i podatny, ale duży i powiązany z ExtPack; przepisać najpierw dekodery PDU i kanały (smartcard, clipboard). |
| Emulowane urządzenia R3: UART, NVMe, XHCI, E1000, VirtIO, LsiLogic | 2–10 tys. każde | Wybiórczo, po pilocie | Duża powierzchnia ataku, ale ścieżki R0 i makra PDM (453 callbacki w `pdmdev.h`). Nowe urządzenia pisać w Ruście; istniejące tylko gdy da się zrezygnować z części R0. |
| VMSVGA / SVGA3d | 0,4 mln | Tylko parsowanie poleceń | Dekoder FIFO/poleceń SVGA do Rusta; backendy DX11/OpenGL/Metal zostają. |
| Guest Additions: VBoxService, VBoxClient | ok. 0,1 mln w R3 | Opcjonalnie | Działa w gościu, więc zysk bezpieczeństwa hosta niewielki. Ma sens przy przepisywaniu Wayland/clipboard. |
| VMM (IEM, HM, NEM, PGM) | 0,98 mln | Nie | Kod krytyczny wydajnościowo, ring-0 i raw-mode, dużo asm i makrogeneracji; ryzyko regresji większe niż zysk. |
| HostDrivers (vboxdrv, vboxnetflt, USB) | 0,12 mln | Nie | Kod jądra na 4 systemy; Rust w jądrze jest dojrzały tylko na Linuksie, a VBox ma własny loader R0. |
| Main API, VBoxSVC, VBoxManage | 0,36 mln | Nie | Warstwa XPCOM/COM, generowana z XIDL; zysk mały. |
| Frontends (Qt GUI) | 0,40 mln | Nie | Qt nie ma sensownego wiązania w Ruście. |
| EFI/BIOS/iPXE, src/libs | 3,7 mln | Nie | Kod zewnętrzny (EDK2, iPXE, OpenSSL, zlib) — śledzić upstream. |

Łącznie kandydaci „Tak” i „Częściowo” to ok. 130 tys. linii, z wybiórczymi urządzeniami i RDP do ok. 250 tys. — 2–3% kodu, ale większość powierzchni ataku gość→host poza samym VMM.

## Architektura integracji

Rust wchodzi przez istniejące granice C-ABI, bez zmiany architektury VirtualBox: każdy moduł to crate eksportujący tę samą strukturę wskaźników funkcji, którą dziś wypełnia kod C++.

Punkty wpięcia, od najłatwiejszego:

1. **HGCM** — `VBOXHGCMSVCFNTABLE` w `include/VBox/hgcmsvc.h`; usługa to `cdylib` z symbolem `VBoxHGCMSvcLoad`. Parametry `VBOXHGCMSVCPARM` owija bezpieczny typ z walidacją typu i długości w jednym miejscu.
2. **Backend obrazów VD** — `VDIMAGEBACKEND` w `include/VBox/vd-image-backend.h`; I/O przez `VDINTERFACEIOINT`, więc parser nie dotyka plików bezpośrednio i da się go fuzzować w izolacji.
3. **Saved state** — owijka na `PCSSMHANDLE` z API typu `read_u32_bounded(max)`, `read_array::<T, N>()`; urządzenia w C++ mogą wołać ją przez FFI przy migracji każdego `pfnLoadExec`.
4. **Urządzenia PDM** — `PDMDEVREGR3` + `PDMDEVHLPR3`; wymaga wygenerowania wiązań (bindgen) do ~450 callbacków i obsługi sekcji krytycznych PDM. Pierwsze urządzenia tylko w R3.
5. **Procesy samodzielne** (Dhcpd) — zwykły binarny crate komunikujący się przez IntNet; najmniej FFI.

Wspólna infrastruktura do zbudowania raz:

- crate `vbox-sys`: bindgen z `include/VBox` i `include/iprt` (typy, kody `VERR_*`, logowanie `LogRel`),
- crate `vbox-rt`: bezpieczne owijki na alokator IPRT, logowanie, sekcje krytyczne, `RTERRINFO`,
- reguła kBuild wywołująca `cargo build --offline` z vendorowanymi zależnościami i przypiętym toolchainem; artefakt `staticlib` linkowany do istniejących `VBoxDD`/`VBoxSharedFolders` albo `cdylib` w miejsce DLL,
- wspólna polityka panic: `panic = "abort"` lub `catch_unwind` na każdej granicy FFI, mapowanie na `VERR_INTERNAL_ERROR`,
- fuzzing (`cargo-fuzz`) dla każdego parsera od pierwszego dnia; korpusy z istniejących testcase’ów (`tstVD`, `tstClipboard*`).

Platformy hosta na start: Windows i Linux x86-64 (`x86_64-pc-windows-msvc`, `x86_64-unknown-linux-gnu`), obie w Ruście tier 1. macOS, ARM64 i Solaris są poza zakresem pierwszych wydań; kod upstreamu dla nich zostaje w repozytorium, ale nie jest budowany ani testowany.

## Plan etapów

Etapy 0–3 to ok. 18–21 miesięcy przy zespole 3–4 osób znających Rusta i FFI; każdy etap kończy się bramką, po której można przerwać bez strat, bo wersja C++ zostaje za flagą.

![Rust wchodzi warstwami: od usług HGCM do urządzeń — plan migracji, 5 etapów, 4 bramki](img/plan-etapow.png)

Pilot HGCM jest wyróżniony: daje najwięcej bezpieczeństwa na linię kodu i weryfikuje całą infrastrukturę (build, FFI, fuzzing) na małym, izolowanym module.

## Rebranding i pierwsze zmiany

Rebranding musi być gotowy przed pierwszym publicznym wydaniem: GPL pozwala rozwijać kod, ale „VirtualBox” i „Oracle” to znaki towarowe Oracle. Zasada: zmieniamy wszystko, co widzi użytkownik i co koliduje z zainstalowanym VirtualBoxem; identyfikatory wewnętrzne zostają, żeby merge z upstreamem był tani.

| Element | Decyzja | Uzasadnienie |
| --- | --- | --- |
| Nazwa produktu i vendor | Zmienić | Zdefiniowane centralnie w `Config.kmk` (linie 106–108: `VBOX_VENDOR`, `VBOX_VENDOR_SHORT`, `VBOX_PRODUCT`), 48 użyć w plikach `.kmk`. |
| GUI: ikony, splash, okno O programie, teksty | Zmienić | „VirtualBox” występuje w 874 plikach frontendu Qt i 82 plikach tłumaczeń; teksty przez skrypt, grafika (1019 plików) tylko ikony i logo. |
| Pakiety i instalatory (deb, rpm, MSI), ścieżki instalacji, katalog konfiguracji użytkownika | Zmienić | Fork musi dać się zainstalować obok Oracle VirtualBox bez nadpisania plików i ustawień. |
| Moduły jądra i usługi (vboxdrv, vboxnetflt, vboxnetadp, vboxusb, `/dev/vboxdrv`, usługi Windows) | Zmienić | Te same nazwy = konflikt przy instalacji; instalator ma wykrywać działający VirtualBox i odmawiać. |
| Rejestracja COM/XPCOM (CLSID serwera, typelib) | Zmienić GUID-y rejestracji, nazwy interfejsów (`IVirtualBox`) zostawić | Bez kolizji w rejestrze Windows, a skrypty i SDK użytkowników działają dalej. |
| Prefiksy `VBox`/`RT` w kodzie, nazwy plików źródłowych | Zostawić | Zmiana dotknęłaby dziesiątek tysięcy plików i zablokowała merge z upstreamem. |
| Urządzenia gościa: PCI vendor `0x80EE`, VMMDev, formaty `.vbox`/`.vdi` | Zostawić | Zgodność z istniejącymi maszynami, Guest Additions i sterownikami gościa wbudowanymi w jądro Linuksa. |
| Nagłówki copyright Oracle (ok. 5,4 tys. plików) | Zostawić | Wymóg licencji; własny copyright tylko w nowych i istotnie zmienionych plikach. |
| Funkcje z Oracle Extension Pack (licencja PUEL) | Nie dystrybuować | Fork może zawierać tylko kod GPL/CDDL; ewentualne odtworzenie tych funkcji to osobna decyzja produktowa. |

Pierwsze zmiany, w kolejności:

1. **Miesiąc 1 — decyzje i repozytorium.** Nazwa sprawdzona przez prawnika (znaki towarowe, domena). Repozytorium z gałęzią `upstream` śledzącą mirror i gałęzią `main` forka. Powtarzalny build na Windows i Linux x86-64 w CI.
2. **Miesiąc 1–2 — podpisywanie kodu**, ścieżka krytyczna: certyfikat EV i atestacja sterowników w Microsoft Partner Center; klucze GPG dla repozytoriów deb/rpm. Wydanie certyfikatu EV wymaga weryfikacji firmy i może trwać tygodnie.
3. **Miesiąc 2–3 — rebranding** według tabeli powyżej, plus test współistnienia z Oracle VirtualBox na każdej platformie.
4. **20 kwietnia 2027 — wydanie 27.04 (tech preview):** upstream 7.2.x z rebrandingiem, bez kodu w Ruście. Równolegle trwa etap 0 migracji (fundamenty Rusta), który trafia do pierwszego wydania półrocznego dopiero po bramce 0.

## Zespół i zasoby

Są dwa warianty obsady. **Docelowy** to 46 zespołów w 10 strumieniach (około 246 osób przy pełnej skali), uruchamianych w czterech falach od stycznia 2027. Podział pracy, zależności i fale są w [planie zespołów](plan-zespolow.md). **Minimalny**, opisany poniżej, to 4,5–7,25 etatu: wystarczy na półroczne wydania, przenoszenie poprawek z upstreamu i pilota w Ruście prowadzonego pojedynczymi strzałami.

Niezależnie od wariantu praca idzie strzałami: każda zmiana to jeden mały PR z własnymi testami, a kod Rust jest za flagą `VBOX_WITH_RUST_<MODUŁ>`.

**Warunek brzegowy:** wszystkie terminy i bramki w tym dokumencie zakładają skompletowaną obsadę przed startem prac. W wariancie docelowym każda fala startuje dopiero z pełnym składem, a bez 9 zespołów fali 0 nie rusza nic. W wariancie minimalnym obowiązuje 4,5 etatu, a 7,25 dla pełnej migracji. Przy mniejszym składzie najpierw wypadają etapy migracji do Rusta, potem przesuwają się wydania; utrzymanie i hotfixy bezpieczeństwa mają pierwszeństwo.

Tabela wariantu minimalnego:

| Rola | Minimum (FTE) | Rekomendowane (FTE) | Zakres |
| --- | --- | --- | --- |
| Lider techniczny / architekt | 1 | 1 | Decyzje architektoniczne (ADR), przegląd kodu FFI i `unsafe`, plan wydań; zna VMM i PDM w C++ |
| Inżynier systemowy C/C++ | 1 | 1,5 | Synchronizacja z upstreamem, poprawki w VMM, urządzeniach i sterownikach jądra, hotfixy |
| Inżynier Rust | 0,5 | 2 | `vbox-sys`/`vbox-rt`, usługi HGCM, parsery, fuzzing; w minimum łączony z rolą security |
| Build i wydania (release engineer) | 1 | 1 | kBuild + cargo, CI, instalatory, podpisywanie i notaryzacja, repozytoria pakietów |
| QA i automatyzacja testów | 1 | 1 | ValidationKit, macierz host × gość, testy aktualizacji i współistnienia z Oracle VirtualBox |
| Bezpieczeństwo | w ramach Rust | 0,5 | Triage CVE z upstreamu i zgłoszeń, kampanie fuzzingu, proces embargo |
| Dokumentacja | dorywczo | 0,25 | Podręcznik (DITA), notatki wydań, rebranding tekstów |
| Razem | 4,5 | 7,25 | |

Poza etatami potrzebne są usługi zewnętrzne: prawnik do znaków towarowych i licencji (jednorazowo przy nazwie, potem przy wątpliwościach) oraz zarządzanie produktem, które w minimum przejmuje lider techniczny.

Zasoby niepersonalne:

- **Farma CI:** maszyny fizyczne, bo testy hypervisora wymagają VT-x/AMD-V bez zagnieżdżenia: procesory Intel i AMD, każdy z Windows i z Linuksem — 4–6 hostów.
- **Podpisywanie kodu:** certyfikat EV do sterowników Windows i konto Microsoft Partner Center; klucze GPG do repozytoriów deb i rpm, trzymane w HSM lub sejfie kluczy.
- **Dystrybucja:** hosting repozytorium kodu, magazyn artefaktów, repozytoria pakietów i CDN dla instalatorów.
- **Kanał bezpieczeństwa:** adres do zgłoszeń z kluczem PGP i polityka ujawniania błędów opublikowana przed pierwszym wydaniem.

Koszty certyfikatów i farmy zależą od dostawcy; do wyceny przez zespół, bo nie zostały sprawdzone w tej analizie.

## SDLC i cykl wydań

Wydania wychodzą dwa razy w roku, w kwietniu i październiku, w dniu kwartalnej publikacji poprawek bezpieczeństwa Oracle; hotfixy wychodzą w styczniu i lipcu oraz poza kalendarzem przy lukach krytycznych. Dzięki temu każda paczka poprawek upstreamu trafia do użytkowników forka najpóźniej w tym samym kwartale.

![Wydania co pół roku: kwiecień i październik, hotfixy pomiędzy — kalendarz kwiecień 2027 – kwiecień 2028](img/kalendarz-wydan.png)

Numeracja `RR.MM` (27.10) z hotfixami `RR.MM.N` (27.10.1); notatki wydania podają bazę upstreamu, np. „oparte na VirtualBox 7.2.26”.

Zasady cyklu:

1. **Planowanie** — lista zakresu wydania ustalana na początku rozwoju; moduł w Ruście wchodzi do wydania tylko po przejściu swojej bramki z „Planu etapów”.
2. **Projekt** — każda zmiana architektury i każdy nowy moduł w Ruście ma krótki dokument decyzji (ADR) w repozytorium.
3. **Implementacja** — gałęzie `main`, `upstream` i `release/RR.MM`; każda zmiana przez pull request; zmiany w FFI, `unsafe` i sterownikach jądra wymagają dwóch zatwierdzeń.
4. **Testy** — przy każdym PR: build Windows i Linux, testy jednostkowe (`tstVD`, `tstClipboard*` i inne), krótki fuzzing; co noc: macierz ValidationKit na hostach fizycznych i długi fuzzing.
5. **Stabilizacja** — feature freeze 10 tygodni przed wydaniem, potem beta (publiczna) i RC 2 tygodnie przed wydaniem; po freeze tylko poprawki błędów.
6. **Wydanie** — podpisane instalatory MSI i pakiety deb/rpm, sumy kontrolne, SBOM i notatki wydania; test aktualizacji z poprzedniego wydania i współistnienia z Oracle VirtualBox.
7. **Hotfix** — tylko z gałęzi `release/RR.MM`, tylko poprawki bezpieczeństwa i regresje; ten sam proces testu i podpisu w skróconej wersji (smoke + testy regresyjne).

## Utrzymanie

Utrzymanie zajmuje ok. 1,5–2 etaty stałego zespołu niezależnie od tempa migracji do Rusta; w składzie minimalnym na rozwój zostaje więc ok. 2,5 etatu.

| Obszar | Częstotliwość | Zasada |
| --- | --- | --- |
| Synchronizacja z upstreamem | co tydzień | Merge mirrora do gałęzi `upstream`, potem do `main`. Upstream dokładał od 18 do 218 commitów miesięcznie (czerwiec–grudzień 2026), a mirror GitHub może spóźniać się względem SVN Oracle. Konflikty w modułach zastąpionych Rustem przenosi autor modułu. |
| Poprawki bezpieczeństwa | kwartalnie + ad hoc | Przegląd każdej paczki CPU Oracle w dniu publikacji. Krytyczne: hotfix do 7 dni. Wysokie: najbliższy hotfix kwartalny. Pozostałe: najbliższe wydanie. |
| Biblioteki zewnętrzne w `src/libs` | z upstreamem | OpenSSL, zlib, libslirp, libpng i inne przychodzą aktualizowane przez Oracle; własne podbicie tylko przy luce, której upstream nie załatał w terminie. |
| Zgodność z nowymi jądrami Linuksa | ok. co 9–10 tygodni | Każde nowe jądro Linuksa może zepsuć kompilację modułów hosta; test na jądrach RC w CI, poprawka w najbliższym hotfixie. |
| Wspierane wydania | ciągle | Każde wydanie półroczne wspierane 12 miesięcy, więc równolegle utrzymywane są najwyżej dwie linie (bieżąca i poprzednia). |
| Nowa wersja główna upstreamu (np. 8.0) | rzadko | Decyzja o przejściu podejmowana osobno; na sam rebase trzeba zarezerwować jeden cykl wydania bez nowych funkcji. |

Każdy obszar musi mieć co najmniej dwie osoby zdolne go prowadzić (build i podpisywanie, sterowniki jądra, FFI w Ruście), żeby urlop lub odejście jednej osoby nie zatrzymało hotfixu.

## Ryzyka i warunki powodzenia

Największe ryzyko to rozjazd z upstreamem: repozytorium jest mirrorem SVN Oracle, który co tydzień dokłada poprawki do tych samych plików, które chcemy zastąpić.

| Ryzyko | Skutek | Ograniczenie |
| --- | --- | --- |
| Poprawki upstream trafiają do plików C++, które zastąpił Rust | Każdy merge wymaga ręcznego przeniesienia logiki | Zachować implementację C++ za flagą `VBOX_WITH_RUST_<MODUŁ>`; monitorować diffy upstream w zastąpionych katalogach; wybierać moduły o niskiej częstotliwości zmian |
| Zgodność saved state i formatów | VM zapisana starszą wersją nie wstaje | Testy round-trip na korpusie stanów z wersji 6.1–7.2; dla dysków porównanie bajt-po-bajcie odczytu z implementacją C++ |
| Build: kBuild + cargo, praca offline, vendoring | Buildy dystrybucji (debian/) przestają działać | `cargo vendor` w repo, przypięty toolchain w `tools/`, reguła kBuild z `--offline --locked` |
| Panic na granicy FFI | Undefined behavior lub crash procesu VM | `panic = "abort"` + `catch_unwind` na eksportach; lint zakazujący `unwrap` w kodzie produkcyjnym |
| `unsafe` w owijkach PDM/SSM | Przesunięcie błędów zamiast ich usunięcia | Cały `unsafe` w `vbox-sys`/`vbox-rt`, reszta z `#![forbid(unsafe_code)]`; Miri i fuzzing na owijkach |
| Licencja | Konflikt GPLv3 / CDDL z zależnościami | Dopuszczać tylko crate’y MIT/Apache-2.0/BSD; `cargo deny` w CI |
| Wydajność urządzeń przeniesionych z R0 do R3 | Wolniejsze I/O dysków i sieci | Na początek tylko urządzenia bez ścieżek R0 (UART, część USB); benchmarki przed/po |

**Warunek brzegowy planu:** plan jest wykonalny tylko przy skompletowanym zespole z sekcji „Zespół i zasoby”. Kalendarz wydań (pierwsze wydanie półroczne 27.10) zakłada pełny skład minimalny najpóźniej na początku rozwoju tego wydania, w kwietniu 2027. Każdy miesiąc opóźnienia w rekrutacji przesuwa bramki migracji o co najmniej tyle samo, a brak roli build i wydań lub QA blokuje same wydania. W wariancie docelowym (46 zespołów) warunek dotyczy każdej fali osobno. Fala 0 (strumień A, B1, B2, G2, H1, I1, J3) musi być pełna w styczniu 2027, a fala 1 przed marcem 2027. Inaczej pilot GuestProperties nie zdąży do 27.04 TP. Szczegóły są w [planie zespołów](plan-zespolow.md). Przegląd składu zespołów przy każdej bramce decyduje, czy kolejny etap startuje.

Dodanie ludzi nie przyspiesza warstwy wspólnej (`vbox-sys`, `vbox-rt`, owijki HGCM, PDM i VD). Jej przepustowość wyznacza górną granicę tempa wszystkich zespołów, więc ma najwyższy priorytet obsady.

Warunki konieczne: kompetencje Rust w zespole przynajmniej na poziomie FFI i `unsafe`, utrzymanie zakresu platform hosta (Windows i Linux x86-64; każda kolejna platforma to dodatkowy build, podpisywanie i macierz testów), oraz uzgodnienie, czy fork ma kiedyś wracać do upstreamu — jeśli tak, każdy moduł musi zachować równoległą wersję C++.

Źródło danych: [danwlew/vrustbox](https://github.com/danwlew/vrustbox), stan na commit `9bdaee97` (2026-12-15); liczby linii policzone `wc -l` na plikach `.c/.cpp/.h/.asm`.
