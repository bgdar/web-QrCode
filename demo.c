
#include "generator/qrcodegen.h"
#include <stdbool.h>
#include <stddef.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

// Function prototypes
static void doSegmentDemo(void);
static void printQr(const uint8_t qrcode[]);

// The main application program.
int main(void) {
  doSegmentDemo();
  return EXIT_SUCCESS;
}

// Creates QR Codes with manually specified segments for better compactness.
static void doSegmentDemo(void) {
  { // Illustration "silver"
    const char *silver0 = "THE SQUARE ROOT OF 2 IS 1.";
    const char *silver1 =
        "41421356237309504880168872420969807856967187537694807317667973799";
    uint8_t qrcode[qrcodegen_BUFFER_LEN_MAX];
    uint8_t tempBuffer[qrcodegen_BUFFER_LEN_MAX];
    bool ok;
    {
      char *concat =
          calloc(strlen(silver0) + strlen(silver1) + 1, sizeof(char));
      if (concat == NULL) {
        perror("calloc");
        exit(EXIT_FAILURE);
      }
      strcat(concat, silver0);
      strcat(concat, silver1);
      ok = qrcodegen_encodeText(concat, tempBuffer, qrcode, qrcodegen_Ecc_LOW,
                                qrcodegen_VERSION_MIN, qrcodegen_VERSION_MAX,
                                qrcodegen_Mask_AUTO, true);
      if (ok)
        printQr(qrcode);
      free(concat);
    }
    {
      uint8_t *segBuf0 =
          malloc(qrcodegen_calcSegmentBufferSize(qrcodegen_Mode_ALPHANUMERIC,
                                                 strlen(silver0)) *
                 sizeof(uint8_t));
      uint8_t *segBuf1 = malloc(qrcodegen_calcSegmentBufferSize(
                                    qrcodegen_Mode_NUMERIC, strlen(silver1)) *
                                sizeof(uint8_t));
      if (segBuf0 == NULL || segBuf1 == NULL) {
        perror("malloc");
        exit(EXIT_FAILURE);
      }
      struct qrcodegen_Segment segs[] = {
          qrcodegen_makeAlphanumeric(silver0, segBuf0),
          qrcodegen_makeNumeric(silver1, segBuf1),
      };
      ok = qrcodegen_encodeSegments(segs, sizeof(segs) / sizeof(segs[0]),
                                    qrcodegen_Ecc_LOW, tempBuffer, qrcode);
      free(segBuf0);
      free(segBuf1);
      if (ok)
        printQr(qrcode);
    }
  }
}

// Prints the given QR Code to the console.
static void printQr(const uint8_t qrcode[]) {
  int size = qrcodegen_getSize(qrcode);
  int border = 4;
  for (int y = -border; y < size + border; y++) {
    for (int x = -border; x < size + border; x++) {
      fputs((qrcodegen_getModule(qrcode, x, y) ? "##" : "  "), stdout);
    }
    fputs("\n", stdout);
  }
  fputs("\n", stdout);
}
