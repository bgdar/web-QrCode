let CURRENT_FILE = "";
document.addEventListener("DOMContentLoaded", () => {
  const btnDownload = document.querySelector("button#download");
  const status = document.getElementById("status");

  // tombol hidden awalnya
  btnDownload.classList.remove("show");

  document.getElementById("qrForm").addEventListener("submit", async (e) => {
    e.preventDefault();

    const valueEl = document.getElementById("value_qrcode");
    const fileEl = document.getElementById("file_name");
    const formatEl = document.querySelector('input[name="format"]:checked');

    const value = valueEl.value.trim();
    const fileName = fileEl.value.trim();
    const format = formatEl?.value;

    console.info("file : ", fileName, "value : ", value, "format : ", format);

    if (!value || !format || !fileName) {
      status.textContent = "Input dan format tidak boleh kosong.";
      btnDownload.classList.remove("show");
      return;
    }

    try {
      const response = await fetch("/api/qr_img/generate", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({
          file_name: fileName,
          value_qrcode: value,
          format: format,
        }),
      });

      if (!response.ok) throw new Error("Request gagal");

      status.textContent = "QR Code berhasil dibuat.";
      CURRENT_FILE = fileName + "." + format;

      // show tombol download
      btnDownload.classList.add("show");

      // clear input fields
      valueEl.value = "";
      fileEl.value = "";
      formatEl.checked = false;
    } catch (err) {
      status.textContent = "Terjadi kesalahan saat membuat QR.";
      btnDownload.classList.remove("show");
    }
  });

  btnDownload.addEventListener("click", async (e) => {
    e.preventDefault();
    if (!CURRENT_FILE) return;

    try {
      const response = await fetch("/qr-img-download/" + CURRENT_FILE);
      if (!response.ok) throw new Error("File tidak ditemukan");

      const blob = await response.blob();
      const url = URL.createObjectURL(blob);
      const a = document.createElement("a");
      a.href = url;
      a.download = CURRENT_FILE;
      a.click();
      URL.revokeObjectURL(url);
    } catch (err) {
      status.textContent = "Gagal mendownload file.";
    }
  });
});
