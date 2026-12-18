# Rain release timings

Median of three process summaries. Times in microseconds per sampled step. Counts over 60 steps. See [raw runs](rain.txt) and [method](README.md).

|Input|Mode|Initial elements|Scroll Δ (65)|Total p50 / p95|Observer p50 / p95|Allocations|Observer allocations|Reconciles|
|---|---|---:|---:|---:|---:|---:|---:|---:|
|move|main|2407|0|577 / 1266|0 / 0|10,600|0|0|
|move|off|2088|0|275 / 2167|0 / 0|7,388|0|0|
|move|compact|2122|0|862 / 977|126 / 143|65,744|0|0|
|move|expanded|2158|0|1116 / 2879|135 / 158|74,527|240|0|
|move|grid|2122|0|906 / 1024|125 / 143|105,151|0|0|
|move|paused|2095|0|274 / 2143|0 / 0|7,337|0|0|
|move|pin|2122|0|807 / 873|125 / 139|65,542|0|0|
|move|compare|2131|0|860 / 946|127 / 141|66,989|0|0|
|stationary|main|2407|0|536 / 583|0 / 0|240|0|0|
|stationary|off|2088|0|31 / 31|0 / 0|180|0|0|
|stationary|compact|2122|0|156 / 175|124 / 138|300|0|0|
|stationary|expanded|2158|0|160 / 177|126 / 142|541|240|0|
|stationary|grid|2122|0|155 / 173|123 / 141|301|0|0|
|stationary|paused|2095|0|31 / 35|0 / 0|181|0|0|
|stationary|pin|2122|0|156 / 326|124 / 134|301|0|0|
|stationary|compare|2131|0|157 / 353|125 / 136|302|0|0|
|wheel|main|2407|3900|798 / 2804|0 / 0|51,355|0|0|
|wheel|off|2088|3900|804 / 2305|0 / 0|27,553|0|0|
|wheel|compact|2122|3900|6327 / 8125|4162 / 5056|977,390|887,012|60|
|wheel|expanded|2158|3900|7599 / 9800|5087 / 6102|1,019,157|894,458|60|
|wheel|grid|2122|3900|6346 / 8519|4209 / 5222|1,018,916|887,012|60|
|wheel|paused|2095|3900|777 / 2195|0 / 0|25,460|0|0|
|wheel|pin|2122|3900|927 / 6929|176 / 4597|206,837|180,073|0|
|wheel|compare|2131|3900|5996 / 7553|3892 / 4322|985,769|892,966|60|
