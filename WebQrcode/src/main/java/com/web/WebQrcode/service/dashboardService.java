package com.web.WebQrcode.service;

import java.io.BufferedReader;
import java.io.IOException;
import java.io.InputStreamReader;
import java.nio.file.Path;
import java.util.Vector;

import org.springframework.context.annotation.Bean;
import org.springframework.stereotype.Service;
import org.springframework.stereotype.Service;

@Service
public class dashboardService {

  private final Path cwd;
  private final Path pathBin;

  public dashboardService() {
    this.cwd = Path.of(System.getProperty("user.dir"));
    this.pathBin = cwd.resolve("src/main/bin");
  }

  public void runQrImg(String input, String format, String name) {

    try {
      Path execPath = pathBin.resolve("qrcode");

      ProcessBuilder processBuilder = new ProcessBuilder(
          // agar tidak ada masalah nantik simmpan selain diresoucre
          execPath.toString(),
          "-input=" + input,
          "-path=" + this.cwd.toString() + "/src/main/resources/static/qr/",
          "-format=" + format,
          "-name=" + name,
          "-type=img");

      processBuilder.directory(cwd.toFile());
      processBuilder.inheritIO();
      processBuilder.start();

    } catch (IOException e) {
      throw new RuntimeException("Gagal menjalankan QR binary", e);
    }
  }

  // hasilkan file text dari hasill ascii
  public Vector<String> runQrText(String input) {
    String path_exec = this.pathBin.toString() + "/qrcode";
    String input_pas = "-input=" + input;
    String path_save = "-path=" + this.pathBin;
    String type = "-type=ascii";

    System.out.println("path : " + path_exec.toString());
    ProcessBuilder exec = new ProcessBuilder(path_exec, input_pas, path_save, type);

    Vector<String> result = new Vector<String>();

    try {
      Process process = exec.start();
      BufferedReader ascii = new BufferedReader(new InputStreamReader(process.getInputStream()));

      String line;
      while ((line = ascii.readLine()) != null) {
        result.add(line);
      }
    } catch (IOException e) {
      e.printStackTrace();
    }

    return result;

  }

}

// qrcode -input=<input> -path=<path> -format=<format> -type=<type> -name=<name>
// 16 │
// 17 │ # untuk ascii
// 18 │ qrcode -input=<input> -path=<path> -type=<type>
