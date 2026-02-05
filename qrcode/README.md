<h1 align="center">
  Engine Qrcode
</h1>

### Format Input

- Type :
  1. `img` : untuk generate Image Qrcode
  2. `ascii` : untuk generate ascii Qrcode
- Default :
  1. `-format` : boleh kosong tapi default nya 'webp'

```bash
# untuk img
qrcode -input=<input> -path=<path> -format=<format> -type=<type>

# untuk ascii
qrcode -input=<input> -path=<path> -type=<type>

# jika ada spasi , gunakan tandan backtick
# example
qrcode -input="ini link atau apalah" -path='/lokasi/save/file.extensi' -format='png'
```

### Target

- Qrcode bisa menerima input dari string untuk generate Qrcode ke image
