# Contoh keluaran: awal Ramadhan 1448 H

Folder ini berisi keluaran Al Falak DPUA v2.2.2 (mesin Modern) untuk penentuan awal Ramadhan 1448 H. Ijtimak geosentrik terjadi pada Sabtu, 6 Februari 2027 pukul 15:56:44 UT (22:56:44 WIB). Hilal dihitung pada saat ghurub tanggal 6, 7, dan 8 Februari 2027.

## Ringkasan

Pada 6 Februari 2027 hilal berada di bawah ufuk di seluruh Indonesia dan di Mekkah, karena ijtimak terjadi setelah ghurub. Kriteria Yallop dan Odeh tidak dihitung pada kondisi ini. Pada 7 Februari 2027 tinggi hilal toposentrik di Indonesia sekitar 5,7° sampai 7,2° dengan elongasi 7,3° sampai 8,3°, sehingga kriteria MABIMS terpenuhi. Menurut kriteria tersebut, 1 Ramadhan 1448 H jatuh pada Senin, 8 Februari 2027.

| Kota | Tanggal | Ghurub Matahari | Ghurub Bulan | Tinggi hilal | Elongasi | MABIMS | Yallop | Odeh |
|---|---|---:|---:|---:|---:|---|---|---|
| Banda Aceh | 6 Feb | 18:49:59 | 18:37:15 | -2,94° | 2,78° | tidak | tidak dihitung | tidak dihitung |
| Jakarta | 6 Feb | 18:17:05 | 18:04:21 | -2,94° | 2,96° | tidak | tidak dihitung | tidak dihitung |
| Ambon | 6 Feb | 18:48:49 | 18:33:16 | -3,59° | 3,65° | tidak | tidak dihitung | tidak dihitung |
| Fakfak | 6 Feb | 18:31:36 | 18:15:27 | -3,73° | 3,79° | tidak | tidak dihitung | tidak dihitung |
| Mekkah | 6 Feb | 18:13:22 | 18:06:13 | -1,55° | 1,29° | tidak | tidak dihitung | tidak dihitung |
| Banda Aceh | 7 Feb | 18:50:10 | 19:22:20 | 7,17° | 8,32° | ya | zona D | zona C |
| Jakarta | 7 Feb | 18:17:00 | 18:44:54 | 6,20° | 8,14° | ya | zona E | zona C |
| Ambon | 7 Feb | 18:48:47 | 19:14:55 | 5,80° | 7,44° | ya | zona F | zona C |
| Fakfak | 7 Feb | 18:31:35 | 18:57:25 | 5,73° | 7,30° | ya | zona F | zona C |
| Mekkah | 7 Feb | 18:13:57 | 18:57:50 | 9,12° | 9,86° | ya | zona B | zona B |

Waktu dalam waktu setempat. Tinggi hilal adalah tinggi pusat piringan Bulan toposentrik dengan refraksi; elongasi adalah elongasi toposentrik.

## Peta visibilitas

Setiap peta menggabungkan peta dunia, arsiran zona visibilitas (opasitas 50%), kontur umur Bulan, kontur tinggi hilal, dan penanda.

| Tanggal | Peta |
|---|---|
| 6 Februari 2027 | [MABIMS](peta/2027-02-06-mabims.png) | [Yallop](peta/2027-02-06-yallop.png) | [Odeh](peta/2027-02-06-odeh.png) | [Turki](peta/2027-02-06-turkey.png) |
| 7 Februari 2027 | [MABIMS](peta/2027-02-07-mabims.png) | [Yallop](peta/2027-02-07-yallop.png) | [Odeh](peta/2027-02-07-odeh.png) | [Turki](peta/2027-02-07-turkey.png) |
| 8 Februari 2027 | [MABIMS](peta/2027-02-08-mabims.png) | [Yallop](peta/2027-02-08-yallop.png) | [Odeh](peta/2027-02-08-odeh.png) | [Turki](peta/2027-02-08-turkey.png) |

Kriteria Yallop mengikuti Yallop (1997, NAO Technical Note 69): ARCV dari selisih tinggi geosentrik tanpa refraksi pada waktu terbaik, lebar sabit toposentrik, zona A sampai F. Kriteria Odeh mengikuti Odeh (2004, Experimental Astronomy 18:39-64): ARCV toposentrik tanpa refraksi, zona A sampai D, dengan zona C (terlihat dengan alat optik) dihitung terlihat.

## Ekspor per kota

| Kota | Lintang | Bujur | Elevasi | Zona waktu |
|---|---:|---:|---:|---|
| Banda Aceh | 5,5483 | 95,3238 | 5 m | UTC+7 |
| Jakarta | -6,2088 | 106,8456 | 12 m | UTC+7 |
| Ambon | -3,6547 | 128,1906 | 5 m | UTC+9 |
| Fakfak | -2,927806 | 132,289102 | 29 m | UTC+9 |
| Mekkah | 21,4225 | 39,8262 | 290 m | UTC+3 |

Folder `ekspor/<tanggal>/` memuat enam berkas untuk setiap kota:

- `<kota>-utama.pdf` dan `<kota>-utama.csv`: laporan utama berisi hasil semua kriteria dan data ephemeris lengkap.
- `<kota>-kriteria.txt` dan `<kota>-kriteria.csv`: rincian parameter setiap kriteria.
- `<kota>-ephemeris.txt` dan `<kota>-ephemeris.csv`: tabel ephemeris geosentrik dan toposentrik beserta selisihnya.
