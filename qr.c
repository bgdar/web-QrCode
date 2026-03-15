#include "generator/qrcodegen.h"
#include "image/TinyPngOut.h"

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>

int main() {

  // Text data
  uint8_t qr0[qrcodegen_BUFFER_LEN_MAX];
  uint8_t tempBuffer[qrcodegen_BUFFER_LEN_MAX];
  bool ok = qrcodegen_encodeText(
      "Hello, world!", tempBuffer, qr0, qrcodegen_Ecc_MEDIUM,
      qrcodegen_VERSION_MIN, qrcodegen_VERSION_MAX, qrcodegen_Mask_AUTO, true);

  if (!ok)
    return 0;

  // encode file nya | mode Write binner
  FILE *file_qr = fopen("qrcode.png", "wb");
  if (file_qr == NULL) {
    perror("Error: fopen");
    return 0;
  }

  struct TinyPngOut png;
  int size = qrcodegen_getSize(qr0);
  const int scale = 10;
  const int imgSize = size * scale;

  if (!TinyPngOut_init(&png, imgSize, imgSize, file_qr)) {
    perror("Error: inisialisasi Png");
    return 0;
  };

  for (int y = 0; y < imgSize; y++) {
    for (int x = 0; x < imgSize; x++) {
      // (... paint qrcodegen_getModule(qr0, x, y)...)
      // Cek apakah pixel ini bagian dari modul QR yang hitam atau putih
      bool black = qrcodegen_getModule(qr0, x / scale, y / scale);
      uint8_t color =
          black ? 0x00 : 0xFF; // Hitam (0) atau Putih (255) ( hexadeciaml )

      // Format RGB (3 byte per pixel)

      uint8_t pixel[3] = {color, color, color};

      TinyPngOut_write(&png, pixel, 1);
    }
  }

  // Binary data
  // uint8_t dataAndTemp[qrcodegen_BUFFER_LEN_FOR_VERSION(7)] = {0xE3, 0x81,
  // 0x82}; uint8_t qr1[qrcodegen_BUFFER_LEN_FOR_VERSION(7)]; ok =
  // qrcodegen_encodeBinary(dataAndTemp, 3, qr1, qrcodegen_Ecc_HIGH, 2, 7,
  //                             qrcodegen_Mask_4, false);

  // tutup file
  fclose(file_qr);
  return 0;
}
