# Rain libraries and dependency performance review
Compared a5a435c632d92705fa184917cb9cdf204c827172 with 8ee06ac2c743036d649e53365b149e3ae1586ac2. Excludes crates/rain-app and docs/. Includes README.md. 16 files, +1114, −3865 lines. Every changed line is covered by the zero-context ranges below, checked against Git line counts. A dash means an empty side. Evidence comes from source review and existing test logs, with no concurrent builds.
## Priorities
1. Measure release startup, RSS and linked size on the expanded Rune feature set before trimming individual features. Lockfile size does not show the cost of compiled code.
2. Profile cold and warm syntax chunks, especially continued strings and comments. Guard public scanner helpers before copying large newline-terminated inputs.
3. Keep the measured wheel and avatar gates. Add timing and allocation measurements for jumps, large tabbed rows and many unique avatars.

## Cargo.lock (+880, −3565)

a5a435c6 has 505 package entries, 6 Rune-prefixed entries and 59 direct Rune dependencies.
8ee06ac2 has 250 package entries, 62 Rune-prefixed entries and 42 direct Rune dependencies.

All changes are resolver metadata. Each range below is mapped to the affected package blocks on both sides. Deletions can include packages reordered by Cargo. A package count alone cannot establish a runtime or binary-size win.

| Main | Feature | Package blocks |
|---|---|---|
| 5–83 | — | accesskit, accesskit_atspi_common, accesskit_consumer, accesskit_macos, accesskit_unix, accesskit_windows |
| 90–102 | — | ahash |
| 112–151 | — | allocator-api2, android-activity, android-properties, android_system_properties |
| 202–222 | — | arboard |
| 235–240 | — | as-raw-xcb-connection |
| 247–429 | — | ash, async-broadcast, async-channel, async-executor, async-io, async-lock, async-process, async-recursion, async-signal, async-task, async-trait, atomic-waker, atspi, atspi-common, atspi-proxies |
| 436–441 | — | base64 |
| 457–477 | — | bit-set, bit-vec, bitflags |
| 506–536 | — | block2, blocking |
| 558–571 | — | bytemuck, bytemuck_derive |
| 579–584 | — | byteorder-lite |
| 591–616 | — | calloop, calloop-wayland-source |
| 624–625 | — | cc |
| 635–640 | — | cfg_aliases |
| 678 | 224 | clap_derive |
| 687–706 | — | clipboard-win, codespan-reporting |
| 714–715 | 240–241 | combine, constant_time_eq |
| 717–786 | 243 | combine, concurrent-queue, console_error_panic_hook, constant_time_eq, core-foundation, core-foundation-sys, core-graphics, core-graphics-types |
| 815–826 | — | crossbeam-utils, crunchy |
| 837–842 | — | cursor-icon |
| 859–942 | — | dispatch, dispatch2, displaydoc, dlib, document-features, downcast-rs, dpi, endi, enumflags2, enumflags2_derive |
| 949–964 | — | errno, error-code |
| 974–1005 | — | event-listener, event-listener-strategy, fastrand, fax |
| 1021–1026 | — | fixedbitset |
| 1050–1111 | — | foldhash, font-types, fontique, foreign-types, foreign-types-macros, foreign-types-shared |
| 1118–1147 | — | futures-io, futures-lite, futures-macro |
| 1161 | — | futures-util |
| 1177–1186 | — | gethostname |
| 1198–1220 | — | getrandom |
| 1234–1291 | — | gpu-allocator, half, harfrust, hashbrown |
| 1297–1299 | — | hashbrown |
| 1307–1318 | — | hermit-abi, hex |
| 1348 | 450 | ico |
| 1352–1504 | 454–455 | icu_collections, icu_locale_core, icu_locale_fallback, icu_locale_fallback_data, icu_normalizer, icu_normalizer_data, icu_properties, icu_properties_data, icu_provider, icu_segmenter, icu_segmenter_data, image, imagesize |
| 1515 | 466 | indexmap |
| 1524 | 475 | inotify |
| 1550–1617 | — | jni, jni-macros, jni-sys, jni-sys-macros, jobserver |
| 1645 | 528 | kqueue-sys |
| 1649–1659 | — | kurbo |
| 1678–1744 | — | libloading, libm, libredox, linebender_resource_handle, linux-raw-sys, litemap, litrs, lock_api |
| 1757–1774 | — | memmap2, memoffset |
| 1807–1884 | — | moxcms, naga, naga-types, ndk, ndk-context, ndk-sys |
| 1891–1899 | — | nom |
| 1906 | 606 | notify |
| 1925 | 625 | notify-types |
| 1935 | — | num-traits |
| 1939–1940 | 638–639 | num_enum, objc2-core-foundation |
| 1942 | 641 | num_enum, objc2-core-foundation |
| 1944–1945 | 643 | num_enum, objc2-core-foundation |
| 1949–1950 | 647–648 | num_enum_derive, objc2-core-services |
| 1952 | 650 | num_enum_derive, objc2-core-services |
| 1954–1957 | 652–653 | num_enum_derive, objc2-core-services |
| 1961–1962 | 657–658 | objc-sys, once_cell |
| 1964 | 660 | objc-sys, once_cell |
| 1967–1968 | 663–664 | objc2, once_cell_polyfill |
| 1970–1974 | 666 | objc2, once_cell_polyfill |
| 1977–1978 | 669–670 | objc2, onig |
| 1980 | 672 | objc2, onig |
| 1982 | 674–677 | objc2, onig |
| 1986–1987 | 681–682 | objc2-app-kit, onig_sys |
| 1989 | 684 | objc2-app-kit, onig_sys |
| 1991–1998 | 686–687 | objc2-app-kit, onig_sys |
| 2002–2003 | 691–692 | objc2-app-kit, percent-encoding |
| 2005–2011 | 694 | objc2-app-kit, percent-encoding |
| 2014–2015 | 697–698 | objc2-av-foundation, pico-args |
| 2017–2026 | 700 | objc2-av-foundation, pico-args |
| 2029–2039 | 703–706 | objc2-cloud-kit, pin-project-lite |
| 2042–2043 | 709–710 | objc2-contacts, pkg-config |
| 2045–2050 | 712 | objc2-contacts, pkg-config |
| 2053–2054 | 715–716 | objc2-core-audio, png |
| 2056 | 718 | objc2-core-audio, png |
| 2058–2061 | 720–724 | objc2-core-audio, png |
| 2065–2066 | 728–729 | objc2-core-audio-types, polycool |
| 2068 | 731 | objc2-core-audio-types, polycool |
| 2070–2071 | 733 | objc2-core-audio-types, polycool |
| 2075–2076 | 737–738 | objc2-core-data, proc-macro2 |
| 2078 | 740 | objc2-core-data, proc-macro2 |
| 2080–2083 | 742 | objc2-core-data, proc-macro2 |
| 2087–2090 | 746–748 | objc2-core-foundation, procwatch |
| 2092–2094 | — | objc2-core-foundation |
| 2096 | — | objc2-core-foundation |
| 2100–2101 | 754–755 | objc2-core-graphics, pulldown-cmark |
| 2103 | 757 | objc2-core-graphics, pulldown-cmark |
| 2105–2109 | 759–761 | objc2-core-graphics, pulldown-cmark |
| 2113–2114 | 765–766 | objc2-core-image, quote |
| 2116 | 768 | objc2-core-image, quote |
| 2118–2121 | 770 | objc2-core-image, quote |
| 2125–2128 | 774–775 | objc2-core-location, rain |
| 2130–2133 | 777–778 | objc2-core-location, rain |
| 2137–2140 | 782–783 | objc2-core-media, rain-app |
| 2142–2148 | 785–802 | objc2-core-media, rain-app |
| 2152–2155 | 806–807 | objc2-core-services, rain-ask |
| 2157–2158 | 809–812 | objc2-core-services, rain-ask |
| 2162–2165 | 816–817 | objc2-core-video, rain-cli |
| 2167–2173 | 819–827 | objc2-core-video, rain-cli |
| 2177–2180 | 831–840 | objc2-encode, rain-comments |
| 2183–2186 | 843–844 | objc2-foundation, rain-core |
| 2188–2192 | 846–851 | objc2-foundation, rain-core |
| 2196–2199 | 855–856 | objc2-foundation, rain-diagram |
| 2201–2203 | 858–862 | objc2-foundation, rain-diagram |
| 2207–2210 | 866–867 | objc2-io-surface, rain-diffview |
| 2212–2216 | 869–873 | objc2-io-surface, rain-diffview |
| 2220–2223 | 877–878 | objc2-link-presentation, rain-git |
| 2225–2228 | 880–883 | objc2-link-presentation, rain-git |
| 2232–2235 | 887–888 | objc2-metal, rain-lab |
| 2237–2240 | 890–896 | objc2-metal, rain-lab |
| 2244–2247 | 900–901 | objc2-metal, rain-overview |
| 2249–2254 | 903–907 | objc2-metal, rain-overview |
| 2258–2261 | 911–912 | objc2-quartz-core, rain-server |
| 2263–2267 | 914–920 | objc2-quartz-core, rain-server |
| 2271–2274 | 924–925 | objc2-quartz-core, rain-syntax |
| 2276–2281 | 927–930 | objc2-quartz-core, rain-syntax |
| 2285–2288 | 934–935 | objc2-symbols, rain-tree |
| 2290–2291 | 937–939 | objc2-symbols, rain-tree |
| 2295–2298 | 943–944 | objc2-ui-kit, rain-triage |
| 2300–2312 | 946–950 | objc2-ui-kit, rain-triage |
| 2316–2317 | 954–955 | objc2-uniform-type-identifiers, raw-window-handle |
| 2319–2324 | 957 | objc2-uniform-type-identifiers, raw-window-handle |
| 2327–2328 | 960–961 | objc2-user-notifications, regex |
| 2330 | 963 | objc2-user-notifications, regex |
| 2332–2336 | 965–968 | objc2-user-notifications, regex |
| 2340–2341 | 972–973 | once_cell, regex-automata |
| 2343 | 975–980 | once_cell, regex-automata |
| 2346–2347 | 983–984 | once_cell_polyfill, regex-syntax |
| 2349 | 986 | once_cell_polyfill, regex-syntax |
| 2352–2353 | 989–990 | onig, resvg |
| 2355 | 992 | onig, resvg |
| 2357–2360 | 994–1000 | onig, resvg |
| 2364–2365 | 1004–1005 | onig_sys, rgb |
| 2367 | 1007 | onig_sys, rgb |
| 2369–2370 | 1009 | onig_sys, rgb |
| 2374–2375 | 1013–1014 | orbclient, ring |
| 2377 | 1016 | orbclient, ring |
| — | 1018–1020 | ring |
| 2380 | 1022–1023 | orbclient, ring |
| 2384–2385 | 1027–1028 | ordered-float, roxmltree |
| 2387 | 1030 | ordered-float, roxmltree |
| 2389 | 1032 | ordered-float, roxmltree |
| 2393–2396 | 1036–1038 | ordered-stream, rune |
| 2398–2399 | 1040–1081 | ordered-stream, rune |
| 2403–2406 | 1085–1087 | os_pipe, rune-a11y |
| 2408–2409 | 1089–1092 | os_pipe, rune-a11y |
| 2413–2416 | 1096–1098 | parking, rune-alloc |
| 2419–2422 | 1101–1108 | parking_lot, rune-brotli, rune-codecs |
| 2424–2425 | 1110 | parking_lot, rune-codecs |
| 2429–2432 | 1114–1116 | parking_lot_core, rune-core |
| 2434 | 1118 | parking_lot_core, rune-core |
| 2436–2438 | 1120–1125 | parking_lot_core, rune-core |
| 2442–2451 | 1129–1131 | parlance, parley, rune-cpu-boot |
| 2453–2458 | 1133–1138 | parley, rune-cpu-boot |
| 2462–2465 | 1142–1144 | parley_data, rune-dbus |
| 2467–2468 | 1146–1147 | parley_data, rune-dbus |
| 2472–2475 | 1151–1153 | parley_emoji, rune-deflate |
| 2478–2481 | 1156–1158 | parley_engine, rune-devtools |
| 2483–2494 | 1160–1180 | parley_engine, rune-devtools |
| 2498–2507 | 1184–1186 | percent-encoding, petgraph, rune-edit |
| 2509–2511 | 1188–1191 | petgraph, rune-edit |
| 2515–2522 | 1195–1213 | phf, rune-el |
| 2526–2529 | 1217–1219 | phf_generator, rune-font |
| 2531–2532 | 1221 | phf_generator, rune-font |
| 2536–2539 | 1225–1227 | phf_macros, rune-gpu |
| 2541–2545 | 1229–1242 | phf_macros, rune-gpu |
| 2549–2552 | 1246–1248 | phf_shared, rune-headless |
| 2554 | 1250 | phf_shared, rune-headless |
| 2558–2567 | 1254–1256 | pico-args, pin-project, rune-highlights |
| 2569 | 1258–1263 | pin-project, rune-highlights |
| 2573–2576 | 1267–1269 | pin-project-internal, rune-host |
| 2578–2580 | 1271–1302 | pin-project-internal, rune-host |
| 2584–2587 | 1306–1308 | pin-project-lite, rune-hunspell |
| 2590–2593 | 1311–1313 | piper, rune-image |
| 2595–2597 | 1315–1326 | piper, rune-image |
| 2601–2604 | 1330–1332 | pkg-config, rune-jpeg |
| 2607–2610 | 1335–1337 | plain, rune-json |
| 2613–2623 | 1340–1342 | png, rune-justify |
| 2626–2629 | 1345–1347 | png, rune-kit |
| 2631–2635 | 1349 | png, rune-kit |
| 2639–2642 | 1353–1355 | polling, rune-kit-core |
| 2644–2649 | 1357–1363 | polling, rune-kit-core |
| 2653–2665 | 1367–1369 | pollster, polycool, rune-layout |
| 2668–2671 | 1372–1374 | portable-atomic, rune-markdown |
| 2674–2677 | 1377–1379 | portable-atomic-util, rune-media-av |
| 2679 | 1381–1392 | portable-atomic-util, rune-media-av |
| 2683–2686 | 1396–1398 | potential_utf, rune-media-surface |
| 2688–2690 | 1400–1411 | potential_utf, rune-media-surface |
| 2694–2703 | 1415–1417 | presser, proc-macro-crate, rune-mermaid |
| 2705 | 1419–1423 | proc-macro-crate, rune-mermaid |
| 2709–2715 | 1427–1429 | proc-macro2, rune-motion |
| 2718–2721 | 1432–1434 | profiling, rune-objc |
| 2724–2727 | 1437–1439 | pulldown-cmark, rune-paint |
| 2729–2731 | 1441–1443 | pulldown-cmark, rune-paint |
| 2735–2750 | 1447–1449 | pxfm, quick-error, quick-xml, rune-present |
| 2752 | 1451–1455 | quick-xml, rune-present |
| 2756–2759 | 1459–1461 | quote, rune-preview |
| 2761 | 1463–1464 | quote, rune-preview |
| 2765–2835 | 1468–1470 | r-efi, rain, rain-app, rain-ask, rain-cli, rain-comments, rune-render-core |
| 2837–2842 | 1472–1484 | rain-comments, rune-render-core |
| 2846–2847 | 1488–1490 | rain-core, rune-render-fx |
| 2849–2854 | 1492–1503 | rain-core, rune-render-fx |
| 2858–2859 | 1507–1509 | rain-diagram, rune-runtime |
| 2861–2865 | 1511–1527 | rain-diagram, rune-runtime |
| 2869–2876 | 1531–1543 | rain-diffview, rune-runtime-a11y |
| 2880–2881 | 1547–1549 | rain-git, rune-runtime-paint |
| 2883–2886 | 1551–1565 | rain-git, rune-runtime-paint |
| 2890–2891 | 1569–1571 | rain-lab, rune-shape |
| 2893–2899 | 1573 | rain-lab, rune-shape |
| 2903–2904 | 1577–1579 | rain-overview, rune-shell |
| 2906–2910 | 1581–1600 | rain-overview, rune-shell |
| 2914–2915 | 1604–1606 | rain-server, rune-spell |
| 2917–2923 | 1608–1616 | rain-server, rune-spell |
| 2927–2928 | 1620–1622 | rain-syntax, rune-staging |
| 2930–2933 | 1624 | rain-syntax, rune-staging |
| 2937–2938 | 1628–1630 | rain-tree, rune-svg |
| 2940–2943 | 1632–1633 | rain-tree, rune-svg |
| 2947–2948 | 1637–1639 | rain-triage, rune-text |
| 2950–2954 | 1641–1657 | rain-triage, rune-text |
| 2958–2973 | 1661–1663 | range-alloc, raw-window-handle, raw-window-metal, rune-text-fonts |
| 2975–2978 | 1665–1675 | raw-window-metal, rune-text-fonts |
| 2982–2985 | 1679–1681 | read-fonts, rune-text-raster |
| 2988–3065 | 1684–1699 | read-fonts, redox_syscall, regex, regex-automata, regex-syntax, renderdoc-sys, resvg, rune-text-raster |
| 3069–3072 | 1703–1705 | resvg, rune-text-types |
| 3074–3080 | 1707–1712 | resvg, rune-text-types |
| 3084–3090 | 1716–1718 | rgb, rune-time |
| 3093–3096 | 1721–1723 | ring, rune-transfer |
| 3098–3100 | 1725 | ring, rune-transfer |
| 3102–3103 | 1727–1735 | ring, rune-transfer |
| 3107–3119 | 1739–1741 | roxmltree, rune-unicode |
| 3122–3184 | 1744–1748 | rune, rune-unix |
| 3188 | 1752 | rune-kit, rune-vector |
| 3190 | 1754 | rune-kit, rune-vector |
| 3192–3193 | 1756–1758 | rune-kit, rune-vector |
| 3195 | 1760 | rune-kit, rune-vector |
| 3199 | 1764 | rune-mermaid, rune-vk-ffi |
| 3201 | 1766 | rune-mermaid, rune-vk-ffi |
| 3203 | 1768 | rune-mermaid, rune-vk-ffi |
| 3207–3212 | 1772 | rune-motion, rune-staging, rune-wayland |
| 3214 | 1774 | rune-staging, rune-wayland |
| 3216 | 1776 | rune-staging, rune-wayland |
| 3220–3225 | 1780–1782 | rune-taffy, rune-webp |
| 3228–3231 | 1785–1787 | rune-wgsl, rustc-demangle |
| 3234–3237 | 1790–1796 | rune-win-com, rustc-hash |
| 3240–3243 | 1799–1801 | rune-win32, rustc-hash |
| 3246–3249 | 1804–1806 | rune-window, rustc_version |
| 3251 | 1808–1820 | rune-window, rustc_version |
| 3255–3258 | 1824–1826 | rune-x11, rustix |
| 3260–3261 | — | rustix |
| 3263–3264 | — | rustix |
| 3268–3271 | 1832–1834 | rune-xkb, rustix |
| 3273–3274 | — | rustix |
| 3276–3277 | — | rustix |
| 3330–3358 | — | scoped-tls, scopeguard, sctk-adwaita, semver |
| 3386 | 1916 | serde_derive |
| 3413–3423 | — | serde_repr |
| 3450–3459 | — | signal-hook-registry |
| 3466–3481 | — | simd_cesu8, simdutf8 |
| 3497–3506 | — | skrifa |
| 3513–3521 | — | slotmap |
| 3528–3582 | — | smithay-client-toolkit, smol_str, spirv, stable_deref_trait, static_assertions |
| 3604–3613 | — | svgtypes |
| 3620 | 2029 | svgtypes |
| 3624–3645 | — | swash, syn |
| 3657–3667 | — | synstructure |
| 3682 | 2058 | syntect |
| 3686–3727 | — | taffy, tempfile, termcolor, thiserror |
| 3734–3745 | 2068 | thiserror, thiserror-impl |
| 3756–3785 | 2079 | thiserror-impl, tiff, tiny-skia |
| 3799–3811 | 2093–2094 | tiny-skia, tiny-skia-path |
| 3837–3856 | — | tinystr, tokio |
| 3878–3927 | 2141 | toml_datetime, toml_edit, toml_parser, toml_writer, tracing, tracing-attributes |
| 3931–3932 | 2145–2146 | toml_parser, tracing-core |
| 3934 | 2148 | toml_parser, tracing-core |
| 3936 | 2150 | toml_parser, tracing-core |
| 3940–3941 | 2154–2155 | toml_writer, tree_magic_mini |
| 3943–3948 | 2157 | toml_writer, tree_magic_mini |
| 3967–3977 | — | uds_windows |
| 4014 | 2212 | ureq |
| 4030 | 2228 | ureq-proto |
| 4036–4057 | — | usvg |
| 4065–4066 | 2241–2242 | usvg |
| 4069 | 2245 | usvg |
| 4073–4074 | 2249–2250 | usvg |
| 4083–4091 | — | utf8_iter |
| 4098–4114 | — | utf_types, uuid |
| 4137–4145 | — | wasip2 |
| 4158–4168 | — | wasm-bindgen-futures |
| 4188 | 2318 | wasm-bindgen-macro-support |
| 4196–4568 | 2326 | wasm-bindgen-shared, wayland-backend, wayland-client, wayland-csd-frame, wayland-cursor, wayland-protocols, wayland-protocols-plasma, wayland-protocols-wlr, wayland-scanner, wayland-sys, web-sys, web-time, webpki-roots, weezl, wgpu, wgpu-core, wgpu-core-deps-apple, wgpu-core-deps-windows-linux-android, wgpu-hal, wgpu-naga-bridge, wgpu-types, winapi-util, windows, windows-collections, windows-core, windows-future, windows-implement, windows-interface |
| 4570–4572 | 2328 | wasm-bindgen-shared, windows-interface |
| 4576–4577 | 2332–2333 | web-sys, windows-link |
| 4579 | 2335–2339 | web-sys, windows-link |
| 4582–4583 | 2342–2343 | webpki-roots, windows-numerics |
| 4585 | 2345 | webpki-roots, windows-numerics |
| 4587–4588 | 2347 | webpki-roots, windows-numerics |
| 4592–4593 | 2351–2352 | winapi-util, windows-result |
| 4595 | 2354 | winapi-util, windows-result |
| 4597 | 2356 | winapi-util, windows-result |
| 4601–4602 | 2360–2361 | windows-link, windows-strings |
| 4604–4607 | 2363 | windows-link, windows-strings |
| 4652–4660 | — | windows-threading |
| 4709–4760 | — | winit |
| 4766–4768 | — | winnow |
| 4780–4883 | — | wit-bindgen, wl-clipboard-rs, writeable, x11-dl, x11rb, x11rb-protocol, xcursor, xkbcommon, xkbcommon-dl, xkeysym, xmlwriter |
| 4889–5071 | 2477 | xtask, yazi, yoke, yoke-derive, zbus, zbus-lockstep, zbus-lockstep-macros, zbus_macros, zbus_names, zbus_xml, zcheapstr, zeno, zerocopy, zerocopy-derive, zerofrom, zerofrom-derive |
| 5080–5114 | — | zerotrie, zerovec, zerovec-derive |
| 5126–5181 | — | zmij, zune-core, zune-jpeg, zvariant, zvariant_derive, zvariant_utils |

## Cargo.toml (+5, −5)

| Main | Feature | Performance assessment |
|---|---|---|
| 26 | 26 | Aligns the Rust compiler requirement and pin. Rebaseline optimized code with identical toolchains when comparing changes. |
| 29–32 | 29–32 | Pins Rune, Rune Kit and Mermaid to fork revision 5d51dd88. Replaces explicit lean Rune flags with defaults. See feature audit below. |

## README.md (+1, −1)

| Main | Feature | Performance assessment |
|---|---|---|
| 32 | 32 | Documentation only. No executable change. |

## crates/rain-comments/src/ui.rs (+35, −34)

| Main | Feature | Performance assessment |
|---|---|---|
| 565 | 565 | Typed on_press callback migration. Captures and action remain equivalent with no new application-side per-frame clone or loop. |
| 665 | 665 | Typed on_press callback migration. Captures and action remain equivalent with no new application-side per-frame clone or loop. |
| 722 | 722 | Typed on_press callback migration. Captures and action remain equivalent with no new application-side per-frame clone or loop. |
| 780 | 780 | Typed on_press callback migration. Captures and action remain equivalent with no new application-side per-frame clone or loop. |
| 831 | 831 | Typed on_press callback migration. Captures and action remain equivalent with no new application-side per-frame clone or loop. |
| 833 | 833 | Typed on_press callback migration. Captures and action remain equivalent with no new application-side per-frame clone or loop. |
| 839 | 839 | Typed on_press callback migration. Captures and action remain equivalent with no new application-side per-frame clone or loop. |
| 844 | 844 | Typed on_press callback migration. Captures and action remain equivalent with no new application-side per-frame clone or loop. |
| 850 | 850 | Typed on_press callback migration. Captures and action remain equivalent with no new application-side per-frame clone or loop. |
| 854 | 854 | Typed on_press callback migration. Captures and action remain equivalent with no new application-side per-frame clone or loop. |
| 907 | 907 | Typed on_press callback migration. Captures and action remain equivalent with no new application-side per-frame clone or loop. |
| 911 | 911 | Typed on_press callback migration. Captures and action remain equivalent with no new application-side per-frame clone or loop. |
| 932 | 932 | Typed on_press callback migration. Captures and action remain equivalent with no new application-side per-frame clone or loop. |
| 934 | 934 | Typed on_press callback migration. Captures and action remain equivalent with no new application-side per-frame clone or loop. |
| 968 | 968 | Typed on_press callback migration. Captures and action remain equivalent with no new application-side per-frame clone or loop. |
| 1023–1030 | 1023–1031 | Adds memo lookup keyed on image identity, size and background instead of constructing a fresh image element each time. Check invalidation, cache growth under churn and rounded corners after removal of explicit clipping. See allocation evidence below. |
| 1089 | 1090 | Typed on_press callback migration. Captures and action remain equivalent with no new application-side per-frame clone or loop. |
| 1153–1154 | 1154–1155 | Typed on_press callback migration. Captures and action remain equivalent with no new application-side per-frame clone or loop. |
| 1494 | 1495 | Typed on_press callback migration. Captures and action remain equivalent with no new application-side per-frame clone or loop. |
| 1524 | 1525 | Typed on_press callback migration. Captures and action remain equivalent with no new application-side per-frame clone or loop. |
| 1558 | 1559 | Typed on_press callback migration. Captures and action remain equivalent with no new application-side per-frame clone or loop. |
| 1565 | 1566 | Typed on_press callback migration. Captures and action remain equivalent with no new application-side per-frame clone or loop. |
| 1591 | 1592 | Typed on_press callback migration. Captures and action remain equivalent with no new application-side per-frame clone or loop. |
| 1643 | 1644 | Typed on_press callback migration. Captures and action remain equivalent with no new application-side per-frame clone or loop. |
| 1677 | 1678 | Typed on_press callback migration. Captures and action remain equivalent with no new application-side per-frame clone or loop. |
| 1719 | 1720 | Typed on_press callback migration. Captures and action remain equivalent with no new application-side per-frame clone or loop. |

## crates/rain-diagram/src/draw.rs (+1, −1)

| Main | Feature | Performance assessment |
|---|---|---|
| 369 | 369 | Typed on_press callback migration. Captures and action remain equivalent with no new application-side per-frame clone or loop. Existing event clone happens on press. |

## crates/rain-diffview/src/state.rs (+20, −15)

| Main | Feature | Performance assessment |
|---|---|---|
| 469 | 469–470 | Viewport width and actual advance stored together in an inline Cell. One extra f32 payload per state. Constant work, no heap. |
| 582 | 583 | Viewport width and actual advance stored together in an inline Cell. One extra f32 payload per state. Constant work, no heap. |
| 1393–1395 | 1394–1396 | Resolve optional side after examining both endpoints. Same two row lookups, stack value copies, no new traversal. Existing split and collect allocates per endpoint. Test reverse drag, explicit opposite sides and two context rows. |
| — | 1399–1402 | Resolve optional side after examining both endpoints. Same two row lookups, stack value copies, no new traversal. Existing split and collect allocates per endpoint. Test reverse drag, explicit opposite sides and two context rows. |
| 1419 | 1424 | Resolve optional side after examining both endpoints. Same two row lookups, stack value copies, no new traversal. Existing split and collect allocates per endpoint. Test reverse drag, explicit opposite sides and two context rows. |
| 1423 | 1428 | Resolve optional side after examining both endpoints. Same two row lookups, stack value copies, no new traversal. Existing split and collect allocates per endpoint. Test reverse drag, explicit opposite sides and two context rows. |
| 1425 | 1430 | Resolve optional side after examining both endpoints. Same two row lookups, stack value copies, no new traversal. Existing split and collect allocates per endpoint. Test reverse drag, explicit opposite sides and two context rows. |
| 1428–1430 | 1433–1435 | Resolve optional side after examining both endpoints. Same two row lookups, stack value copies, no new traversal. Existing split and collect allocates per endpoint. Test reverse drag, explicit opposite sides and two context rows. |
| 1435 | 1440 | Resolve optional side after examining both endpoints. Same two row lookups, stack value copies, no new traversal. Existing split and collect allocates per endpoint. Test reverse drag, explicit opposite sides and two context rows. |
| 1951–1952 | 1956–1957 | Viewport width and actual advance stored together in an inline Cell. One extra f32 payload per state. Constant work, no heap. |
| 1956 | 1961 | Viewport width and actual advance stored together in an inline Cell. One extra f32 payload per state. Constant work, no heap. |

## crates/rain-diffview/src/state/vim.rs (+3, −3)

| Main | Feature | Performance assessment |
|---|---|---|
| 285 | 285 | Read measured viewport metrics for cursor reveal instead of a fixed estimate. Constant time. Verify scale and font changes. |
| 291 | 291 | Read measured viewport metrics for cursor reveal instead of a fixed estimate. Constant time. Verify scale and font changes. |
| 883 | 883 | Test fixture supplies explicit width and advance. |

## crates/rain-diffview/src/view.rs (+29, −18)

| Main | Feature | Performance assessment |
|---|---|---|
| 1–4 | 1 | Documentation only. No executable change. |
| 96 | — | Removes the fixed width estimate. |
| 388 | 384 | Stores width and advance together per viewport change. |
| — | 417–418 | Eager overscan moves bounded work into the current commit. Check peak latency on large jumps and tall rows. |
| 500 | — | Documentation only. No executable change. |
| 644 | 641 | Measure the zero glyph once per Look. Adds a lookup even for an empty view. Avoids repeated width-cache access for rows. |
| — | 696 | Hash advance bits for memo invalidation. Fixed work per digest. |
| 1267 | 1265 | Typed on_press callback migration. Captures and action remain equivalent with no new application-side per-frame clone or loop. |
| 1479 | 1477 | Typed on_press callback migration. Captures and action remain equivalent with no new application-side per-frame clone or loop. |
| 1597 | 1595 | Reuse Look width in the row path. |
| 1614 | 1612–1613 | Replace tabs with spaces in the cursor glyph and measure the owned result. Adds a scan over the glyph. |
| 1622 | 1621 | Move the glyph instead of allocating another owned copy. |
| — | 1624–1625 | One extra linear tab search per displayed row built. Consider propagating a tab flag from padding if profiling attributes significant cost. |
| — | 1627–1629 | Force one column for previously padded tab stops. Check copied bytes against visual position. |
| 1647 | 1651 | Typed on_press callback migration. Captures and action remain equivalent with no new application-side per-frame clone or loop. |
| 1761 | 1765 | Typed on_press callback migration. Captures and action remain equivalent with no new application-side per-frame clone or loop. |
| 1834 | 1838 | Typed on_press callback migration. Captures and action remain equivalent with no new application-side per-frame clone or loop. |
| 1965 | 1969 | Typed on_press callback migration. Captures and action remain equivalent with no new application-side per-frame clone or loop. |
| 2095 | 2099–2106 | Preallocate marker buffer and append pipe without format. One scan for tabs and a scalar loop only on tabbed prefixes. Existing long-prefix fallback bounds this path. |

## crates/rain-diffview/tests/long_lines.rs (+7, −2)

| Main | Feature | Performance assessment |
|---|---|---|
| 286 | 286–291 | Test uses measured font width for sideways scrolling assertions. No production change. |
| 289 | 294 | Test uses measured font width for sideways scrolling assertions. No production change. |

## crates/rain-syntax/src/fast.rs (+70, −181)

| Main | Feature | Performance assessment |
|---|---|---|
| 1–6 | 1 | Documentation only. No executable change. |
| 8 | 3 | Imports Rune Highlighter API. No runtime work in imports. |
| 10–64 | 5–21 | Replaces bespoke C# keyword logic with Rune, normalizes aliases, lowercases an owned string and starts a next-line probe. See chunk costs below. |
| 66–92 | 23–29 | Rune token lookup and preallocated owned output copy replace manual token logic. Still O(tokens) on a cache hit. |
| 94–117 | 31–37 | Removes manual word and SCSS comment handling. Adjusts token boundaries, trailing whitespace and CRLF in one output pass. Validate UTF-8 ranges and blank lines. |
| 119 | 39–44 | Removes manual word and SCSS comment handling. Adjusts token boundaries, trailing whitespace and CRLF in one output pass. Validate UTF-8 ranges and blank lines. |
| 121–133 | 46 | Removes manual word and SCSS comment handling. Adjusts token boundaries, trailing whitespace and CRLF in one output pass. Validate UTF-8 ranges and blank lines. |
| 135–139 | 48 | Removes manual word and SCSS comment handling. Adjusts token boundaries, trailing whitespace and CRLF in one output pass. Validate UTF-8 ranges and blank lines. |
| 142–161 | 51–57 | Replaces previous continuation logic with comment, JS template and quoted-string opener inference. Worst case reverse token walk with bounded prefix checks. See boundary tests below. |
| 163–174 | 59–63 | Replaces previous continuation logic with comment, JS template and quoted-string opener inference. Worst case reverse token walk with bounded prefix checks. See boundary tests below. |
| — | 65–76 | Replaces previous continuation logic with comment, JS template and quoted-string opener inference. Worst case reverse token walk with bounded prefix checks. See boundary tests below. |
| 182–198 | 83–87 | Public C# and SCSS wrappers call scan directly. They bypass the Rain chunk cap before allocating the probe. |

## crates/rain-syntax/src/lib.rs (+34, −18)

| Main | Feature | Performance assessment |
|---|---|---|
| 2 | 2 | Documentation only. No executable change. |
| 26 | 26 | Documentation only. No executable change. |
| — | 116–120 | Additional palette entries. Fixed construction cost. |
| 208 | 213–219 | Explicit resumable language list limits accidental auto scanning. Unknown tags may lose colour or use a different engine. Verify fallback latency. |
| 286–287 | 297 | Documentation only. No executable change. |
| 297 | 307 | Documentation only. No executable change. |
| 299 | 309 | Documentation only. No executable change. |
| 312–313 | 322–327 | Reuses normalized key for engine selection instead of repeating language_key. Lowercase conversions remain. |
| 329 | 343–346 | Additional constant token mappings in the per-span match. |
| 434 | 451–453 | Early return for absent language skips joining and lexing. |
| 443 | 462 | Use already resolved key. Continued chunks can still allocate the joined source. |
| 450–453 | 469–470 | Consolidates builtins through scan and obtains continuation during lexing. |
| 455–456 | 472 | Use returned continuation only for complete chunks. Existing carry can be reused. |

## crates/rain-syntax/tests/syntax.rs (+20, −8)

| Main | Feature | Performance assessment |
|---|---|---|
| 7 | 7 | Test-only change. Requires plain unknown tags, alias continuity and bounded work. No production overhead. |
| 204 | 204 | Test-only change. Requires plain unknown tags, alias continuity and bounded work. No production overhead. |
| 206–210 | 206–207 | Test-only change. Requires plain unknown tags, alias continuity and bounded work. No production overhead. |
| 215 | 212–227 | Test-only change. Requires plain unknown tags, alias continuity and bounded work. No production overhead. |

## crates/rain-tree/Cargo.toml (+0, −3)

| Main | Feature | Performance assessment |
|---|---|---|
| 11–13 | — | Drops a test dependency. No production hot path change. Other workspace consumers still use serde_json. |

## crates/rain-tree/src/view.rs (+7, −9)

| Main | Feature | Performance assessment |
|---|---|---|
| 457 | 457 | Typed on_press callback migration. Captures and action remain equivalent with no new application-side per-frame clone or loop. |
| 482 | 482 | Typed on_press callback migration. Captures and action remain equivalent with no new application-side per-frame clone or loop. |
| 606 | 606 | Typed on_press callback migration. Captures and action remain equivalent with no new application-side per-frame clone or loop. |
| 717–721 | 717–719 | Same kit style creation followed by two field assignments. No extra clone or collection. |
| 801 | 799 | Typed on_press callback migration. Captures and action remain equivalent with no new application-side per-frame clone or loop. |

## crates/rain-tree/tests/view.rs (+1, −1)

| Main | Feature | Performance assessment |
|---|---|---|
| — | 7 | Switches test JSON value import to Rune. No production cost. |
| 9 | — | Switches test JSON value import to Rune. No production cost. |

## rust-toolchain.toml (+1, −1)

| Main | Feature | Performance assessment |
|---|---|---|
| 2 | 2 | Aligns the Rust compiler requirement and pin. Rebaseline optimized code with identical toolchains when comparing changes. |

## Feature audit
Rune defaults in ../rune/crates/rune/Cargo.toml line 10 enable devtools, media, PDF preview, headless, CPU boot, full text, accessibility and virtual lists among others. Some are platform-specific. Rain previously requested accessibility, embedded fonts and SVG explicitly with defaults disabled. Rune Kit defaults and markdown also contribute to the feature union. Rune Kit Core requests full-runtime, icons, full text and virtual lists. Mermaid requests full text. Compare target-specific cargo tree -e features output, clean build time, stripped size, launch to first frame and RSS. Verify inspector, selection, accessibility, image formats, fonts and platform startup before cutting features. These are unmeasured risks.

## Evidence and remaining probes
An earlier test log reports 15 commits, 180 line rows, zero layouts or rekeys and 28,942 allocations for wheel frames inside one file. It also shows a pre-fix avatar failure of 10,182 picture versus 10,174 initials allocations. A later rerun shows author_pictures_cost_no_more_per_frame_than_initials passing. Neither log establishes wall time, retained memory or a comparison against main.

Rune Kit Core syntax/highlighter.rs lines 36–89 cache token results, but Rain still allocates a newline probe and copies spans into a mutable output vector. Continued chunks can copy source twice via the opener join and probe. Compare allocations per 32 KiB chunk on cold and warm scans. Consider composing opener and probe in one buffer and passing a canonical language key once. Public fast::scss and fast::csharp can copy arbitrarily large input before Rune applies its own limit. Handle oversized input before the probe while retaining UTF-8 boundaries. Exercise exact-cap input, CRLF, non-ASCII text, long raw-string fences, nested comments, interpolated strings and split chunks against whole-file lexing. The 8-byte prefix heuristic cannot represent every valid delimiter.
