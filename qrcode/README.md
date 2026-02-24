<h1 align="center">
  Engine Qrcode
</h1>

> Gunakan argument untuk generate QeCode jadi , bahasa lain cukup panggil executable nya dan tambahka parameter aja

### Format Input

- type : pilih salah 1 type apakah **img** atau **ascii**
- input : masukan text atau url , link untuk di generate qrcode
- path : lokasi qrcode file di save
- format : format jika memilih yang img ( default webp)
- name : nama file jika memilih img

```bash
# untuk img
qrcode -input=<input> -path=<path> -format=<format> -type=<type> -name=<name-file>

# untuk ascii
qrcode -input=<input> -path=<path> -type=<type>

# jika ada spasi , gunakan tandan petik 2 atau 1
# example akan menghasilkan file qrcode.png di lokasi '/lokasi/save/'
cargo run --  -input="ini link atau apalah" -path='/home/dar05/developer/web-Qrcode/qrcode/' -name="qrcode" -format='png' -type="img"
```

### Target

- Qrcode bisa menerima input dari string untuk generate Qrcode ke image
