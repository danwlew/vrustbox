# vrustbox: plan pracy dla kilkudziesięciu zespołów

Ten dokument rozpisuje migrację do Rusta i utrzymanie forka na 46 zespołów w 10 strumieniach. Uzupełnia [analizę migracji](analiza-migracji-do-rusta.md): tam są powody i architektura, tu podział pracy, zależności i kolejność startu.

## Zasada pracy: strzały

Każda zmiana to **strzał**, czyli najmniejsza zmiana, która sama coś daje i sama się broni:

- jeden PR, jeden moduł, najwyżej około 400 zmienionych linii kodu (bez testów i danych testowych);
- własne testy, które przechodzą w CI na Linuksie i Windows x86-64;
- kod Rust, który zastępuje C++, jest wyłączony flagą `VBOX_WITH_RUST_<MODUŁ>`, dopóki zespół QA nie potwierdzi zgodności; wersja C++ zostaje w repozytorium;
- zmiana w warstwie wspólnej (`vbox-sys`, `vbox-rt`, `vbox-hgcm`, `vbox-pdm`, `vbox-vd`) idzie przez zespół właściciela tej warstwy, nigdy bezpośrednio;
- nie przechodzi review bez opisu: co zmienia, czego nie zmienia, jak było sprawdzone.

Wzór: strzał 1 to [PR #2](https://github.com/danwlew/vrustbox/pull/2). Dodaje sam crate `vbox-sys` z typami ABI HGCM, testy zgodności stałych z nagłówkami C i job CI. Nie zmienia żadnego pliku C/C++.

## Struktura

| Poziom | Skład | Odpowiada za |
| --- | --- | --- |
| Zespół | 5 osób: lider techniczny, 3 programistów, 1 QA | Swoje moduły: kod, testy, flaga, dokumentacja modułu |
| Strumień | 3–7 zespołów, lider strumienia | Kolejność strzałów w strumieniu, zależności między zespołami |
| Rada architektury | Liderzy strumieni A, B, G, H i architekt główny | ADR, zmiany API warstw wspólnych, decyzja o włączeniu flagi domyślnie |
| Pociąg wydań | Strumień B + lider wydania | Kalendarz 27.04 / 27.10 / 28.04, feature freeze, hotfixy |

Zespoły platformowe (strumień A) mają po 6 osób, bo ich API blokuje wszystkich pozostałych.

## Strumienie i zespoły

### A. Platforma Rust (5 zespołów)

| Zespół | Zakres | Pierwsze strzały | Zależy od |
| --- | --- | --- | --- |
| A1 `vbox-sys` | Deklaracje C ABI, później generowane bindgenem; testy zgodności z `include/` | Typy HGCM (PR #2); typy PDM; typy VD | — |
| A2 `vbox-rt` | Porty IPRT bez `unsafe`: UTF-8, wzorce, parsowanie liczb, czas, logowanie | Walidator UTF-8 1:1 z IPRT; dopasowanie wzorców `RTStrSimplePattern*` | A1 |
| A3 `vbox-hgcm` | Bezpieczna owijka usług HGCM: parametry, wywołania asynchroniczne, eksport `VBoxHGCMSvcLoad` | Widok parametrów; obsługa `PendingCall`; makro eksportu | A1 |
| A4 `vbox-pdm` | Owijka urządzeń i sterowników PDM (`PDMDEVREG`, `PDMDRVREG`), SSM | Rejestracja sterownika R3 bez urządzenia; zapis i odczyt SSM | A1, A2 |
| A5 `vbox-vd` | Owijka backendów obrazów dysków (`VDIMAGEBACKEND`), interfejs I/O | Backend tylko do odczytu; adapter I/O | A1, A2 |

### B. Build, CI i wydania (5 zespołów)

| Zespół | Zakres | Pierwsze strzały | Zależy od |
| --- | --- | --- | --- |
| B1 kBuild + cargo | Reguła kBuild dla crate'ów, `--offline --locked`, vendoring, przypięty toolchain | Reguła dla jednej biblioteki cdylib; `cargo vendor` w repozytorium | — |
| B2 Farma CI | Maszyny z VT-x/AMD-V (Intel i AMD, Windows i Linux), runnery, cache | 4 hosty fizyczne; job z prawdziwym uruchomieniem VM | — |
| B3 Windows | Instalator MSI, podpisywanie EV, sterowniki, zgodność z hardeningiem | Podpis bibliotek Rust w buildzie z hardeningiem | B1 |
| B4 Linux | Paczki deb/rpm, repozytoria, klucze GPG, moduły jądra | Paczka deb z biblioteką Rust | B1 |
| B5 Pociąg wydań | Kalendarz, freeze, RC, notatki wydań, hotfixy w 7 dni | Proces RC dla 27.04 TP | B1–B4 |

### C. Usługi HGCM (7 zespołów)

| Zespół | Zakres (`src/VBox/HostServices/`) | Pierwsze strzały | Zależy od |
| --- | --- | --- | --- |
| C1 GuestProperties (pilot) | `GuestProperties/` | Flagi i walidacja; magazyn właściwości; powiadomienia; glue HGCM; port `tstGuestPropSvc`; flaga kBuild | A1–A3, B1 |
| C2 HostChannel | `HostChannel/` | Port logiki kanałów z testami | A3 |
| C3 DragAndDrop | `DragAndDrop/` | Parser i walidacja wiadomości | A3 |
| C4 GuestControl | `GuestControl/` | Kolejki wiadomości gość–host | A3 |
| C5 SharedClipboard | `SharedClipboard/` (część host) | Konwersje formatów schowka; protokół transferów | A3 |
| C6 SharedFolders | `SharedFolders/` | Normalizacja i walidacja ścieżek (najważniejsze dla bezpieczeństwa); mapowania | A3, G2 |
| C7 Uwierzytelnianie VRDE | `auth/` | Moduł uwierzytelniania PAM/Windows | A3 |

### D. Obrazy dysków (6 zespołów)

| Zespół | Zakres (`src/VBox/Storage/`) | Pierwsze strzały | Zależy od |
| --- | --- | --- | --- |
| D1 RAW, CUE | `RAW.cpp`, `CUE.cpp` | Parser CUE; backend RAW tylko do odczytu | A5 |
| D2 VDI | `VDI.cpp` | Odczyt nagłówka i mapy bloków; potem zapis | A5, H3 |
| D3 VHD, VHDX | `VHD.cpp`, `VHDX.cpp` | Odczyt; porównanie bajt po bajcie z C++ | A5, H3 |
| D4 VMDK | `VMDK.cpp` | Parser deskryptora; odczyt sparse | A5, H3 |
| D5 QCOW, QED, Parallels, DMG | pozostałe backendy | Tylko odczyt; import | A5 |
| D6 Szyfrowanie | `VDFilterCrypt.cpp`, `VDKeyStore.cpp` | Parser magazynu kluczy | A5, G2 |

### E. Urządzenia i sterowniki ring-3 (6 zespołów)

| Zespół | Zakres (`src/VBox/Devices/`) | Pierwsze strzały | Zależy od |
| --- | --- | --- | --- |
| E1 Port szeregowy | `Serial/` (`DrvChar`, `DrvTCP`, `DrvNamedPipe`, `DrvRawFile`) | `DrvRawFile`; potem `DrvTCP` | A4 |
| E2 Sterowniki sieci R3 | `Network/` (`DrvNetSniffer`, `Pcap`, `DrvUDPTunnel`, `DrvNetShaper`) | Zapis pcap; sniffer | A4 |
| E3 NAT | `Network/DrvNAT.cpp`, `slirp/` | Parser pakietów; NAT poza ścieżką danych | A4, G1 |
| E4 USB | `USB/` (proxy, VUSB) | Parser deskryptorów USB | A4, G1 |
| E5 Audio | `Audio/` (backendy hosta) | Jeden backend Linux; jeden Windows | A4 |
| E6 Wejście i drobne urządzenia | `Input/`, `Misc/` | Urządzenia bez ścieżek R0 | A4 |

Urządzenia z kodem ring-0 i wszystko w VMM zostaje w C/C++ (patrz analiza, sekcja o mapie podsystemów).

### F. Parsery i formaty (4 zespoły)

| Zespół | Zakres | Pierwsze strzały | Zależy od |
| --- | --- | --- | --- |
| F1 OVF/OVA | Import i eksport appliance (Main) | Parser OVF tylko do odczytu | A2, G1 |
| F2 Systemy plików | VISO, ISO 9660, UDF, FAT (IPRT VFS) | Czytnik ISO 9660 | A2, G1 |
| F3 Instalacja nienadzorowana | Szablony i konfiguracja | Parser szablonów | A2 |
| F4 Archiwa | Pakiety rozszerzeń (tar, gzip), weryfikacja podpisów | Czytnik tar | A2, G1 |

### G. Bezpieczeństwo (3 zespoły)

| Zespół | Zakres | Pierwsze strzały |
| --- | --- | --- |
| G1 Fuzzing | cargo-fuzz, korpusy, ciągłe kampanie, różnicowe testy Rust vs C++ | Fuzzer dla C1 i D1 |
| G2 Przegląd `unsafe` i FFI | Akceptacja każdego `unsafe` w warstwach wspólnych, Miri, audyt zależności (`cargo deny`) | Lista reguł review; `cargo deny` w CI |
| G3 CVE i embargo | Triage zgłoszeń i CVE z upstreamu, hotfixy bezpieczeństwa w 7 dni | Polityka ujawniania; kanał zgłoszeń z PGP |

### H. Jakość (4 zespoły)

| Zespół | Zakres | Pierwsze strzały |
| --- | --- | --- |
| H1 ValidationKit | Integracja testów VirtualBox z CI farmy | Smoke test: start i zamknięcie VM |
| H2 Macierz host × gość | Windows i Linux jako host, główne systemy gościa | Macierz minimalna dla 27.04 |
| H3 Zgodność | Saved state 6.1–7.2, obrazy dysków bajt po bajcie, testy różnicowe C++ vs Rust | Korpus obrazów dysków i stanów |
| H4 Wydajność | Benchmarki I/O, sieci, startu VM; porównanie przed i po | Bazowe pomiary wersji C++ |

### I. Upstream i utrzymanie C/C++ (3 zespoły)

| Zespół | Zakres |
| --- | --- |
| I1 Synchronizacja z upstreamem | Codzienny merge z mirrorem SVN Oracle; sygnalizacja zmian w modułach przenoszonych do Rusta |
| I2 Hotfixy C/C++ | Poprawki w kodzie, który zostaje w C/C++; backporty do gałęzi wydań |
| I3 VMM i sterowniki jądra | Utrzymanie VMM, IEM, sterowników hosta; poza zakresem migracji |

### J. Produkt i dokumentacja (3 zespoły)

| Zespół | Zakres |
| --- | --- |
| J1 Dokumentacja | Podręcznik DITA, notatki wydań, dokumentacja dla programistów Rust |
| J2 Rebranding | Nazwy w GUI, instalatorach, ścieżkach i komunikatach, etapami po zmianach w kodzie |
| J3 Licencje i znaki towarowe | Zgodność z GPLv3 i CDDL, noty o modyfikacjach, nazwa produktu, kontakt z prawnikiem |

## Zależności

```mermaid
flowchart LR
  A1[A1 vbox-sys] --> A2[A2 vbox-rt]
  A1 --> A3[A3 vbox-hgcm]
  A1 --> A4[A4 vbox-pdm]
  A1 --> A5[A5 vbox-vd]
  A2 --> A4
  A2 --> A5
  B1[B1 kBuild + cargo] --> B3[B3 Windows]
  B1 --> B4[B4 Linux]
  A3 --> C[C1–C7 usługi HGCM]
  A5 --> D[D1–D6 obrazy dysków]
  A4 --> E[E1–E6 urządzenia R3]
  A2 --> F[F1–F4 parsery]
  B1 --> C
  H3[H3 zgodność] --> D
  G1[G1 fuzzing] --> E3[E3 NAT, E4 USB, F]
  G2[G2 przegląd unsafe] --> C6[C6 SharedFolders, D6]
```

Wąskie gardło to strumień A i zespół B1: dopóki warstwa wspólna i reguła kBuild nie są gotowe, pozostałe zespoły mogą tylko przygotowywać testy i korpusy. Dlatego startują pierwsze i dostają najlepszych ludzi.

## Kolejność startu (fale)

| Fala | Start | Zespoły | Bramka wyjścia |
| --- | --- | --- | --- |
| 0. Fundament | styczeń 2027 | A1, A2, A3, B1, B2, G2, H1, I1, J3 (9) | CI zielone na obu hostach; reguła kBuild buduje jedną bibliotekę Rust; reguły review `unsafe` przyjęte |
| 1. Pilot | marzec 2027 | A4, A5, C1, C2, D1, E1, B3, B4, B5, G1, H3, I2, J1 (13) | GuestProperties w Ruście za flagą w 27.04 TP; testy różnicowe C++ vs Rust bez różnic |
| 2. Rozszerzenie | lipiec 2027 | C3, C4, C5, D2, D3, E2, F1, F2, G3, H2, H4, J2 (12) | Pierwsze moduły z flagą włączoną domyślnie w 27.10 GA |
| 3. Pełna skala | styczeń 2028 | C6, C7, D4, D5, D6, E3, E4, E5, E6, F3, F4, I3 (12) | Moduły o najwyższym ryzyku (SharedFolders, NAT, USB, szyfrowanie) za flagą w 28.04 |

Fala startuje dopiero po bramce poprzedniej. Zespół fali, która jeszcze nie ruszyła, nie powstaje „na zapas”: rekrutacja idzie falami.

## Przykład: strzały zespołu C1

| Strzał | Zmiana | Test |
| --- | --- | --- |
| 1 | `vbox-sys`: typy ABI HGCM (PR #2, zrobione) | Zgodność stałych z nagłówkami, układ struktur |
| 2 | `vbox-rt`: walidator UTF-8 zgodny z IPRT | Przypadki z IPRT, w tym sekwencje 5- i 6-bajtowe |
| 3 | `vbox-rt`: dopasowanie wzorców `*`, `?`, `\|` | Zgodność z C na losowych danych; ochrona przed wykładniczym czasem |
| 4 | Flagi właściwości: parsowanie i zapis | Wektory z `tstGuestPropSvc.cpp` |
| 5 | Magazyn właściwości i uprawnienia | Przypadki odczytu, zapisu i usuwania z testu C++ |
| 6 | Kolejka powiadomień i oczekujący klienci | Scenariusze powiadomień z testu C++ |
| 7 | `vbox-hgcm` + biblioteka `VBoxGuestPropSvc` | Pełny port `tstGuestPropSvc` przez C ABI |
| 8 | Flaga `VBOX_WITH_RUST_GUESTPROPS` w kBuild | Build z flagą i bez na obu hostach |
| 9 | Fuzzer wywołań gościa | Kampania G1 bez awarii |

## Zasoby

| Pozycja | Liczba |
| --- | --- |
| Zespoły | 46 (A 5, B 5, C 7, D 6, E 6, F 4, G 3, H 4, I 3, J 3) |
| Osoby w zespołach | 235 (5 zespołów po 6 osób, 41 po 5) |
| Liderzy strumieni i architekt główny | 11 |
| Razem przy pełnej skali (fala 3) | około 246 osób |
| Szczyt fali 0 | 9 zespołów, około 50 osób |
| Szczyt fali 1 | 22 zespoły, około 115 osób |

Farma CI rośnie razem z falami: 4–6 hostów w fali 0, około 20 w fali 2, około 40 w fali 3 (każdy zespół C, D, E potrzebuje własnych slotów na testy z prawdziwą VM). Koszty farmy, certyfikatów i ludzi trzeba wycenić z dostawcami; ta analiza ich nie sprawdzała.

Warto pamiętać, że dodanie ludzi nie przyspiesza warstwy wspólnej. Strumień A ma stałą przepustowość, a każdy nowy zespół C–F zwiększa obciążenie jego review. Przy więcej niż około 30 aktywnych zespołach rada architektury musi zatwierdzać API z wyprzedzeniem jednej fali.

## Warunek brzegowy

Plan jest wykonalny tylko wtedy, gdy zespoły każdej fali są skompletowane przed jej startem. Konkretnie:

- **fala 0 musi mieć wszystkie 9 zespołów** (strumień A, B1, B2, G2, H1, I1, J3); bez nich żaden zespół fali 1 nie startuje;
- zespół bez lidera technicznego albo bez QA nie przejmuje modułu;
- każdy miesiąc opóźnienia rekrutacji fali przesuwa jej bramkę i wszystkie późniejsze fale o co najmniej tyle samo;
- jeśli fala 1 nie ruszy do kwietnia 2027, pilot GuestProperties nie zdąży do 27.04 TP i przechodzi do 27.10;
- przy braku finansowania pełnej skali obowiązuje wariant minimalny z analizy (4,5–7,25 etatu): utrzymanie i wydania mają pierwszeństwo, a migracja idzie strzałami tylko w zespole C1.

Przegląd obsady przy każdej bramce decyduje, czy kolejna fala startuje.
