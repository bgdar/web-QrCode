package com.web.WebQrcode.controller;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.Paths;

import org.springframework.core.io.Resource;
import org.springframework.core.io.UrlResource;
import org.springframework.http.HttpHeaders;
import org.springframework.beans.factory.annotation.Autowired;
import org.springframework.http.ResponseEntity;
import org.springframework.web.bind.annotation.GetMapping;
import org.springframework.web.bind.annotation.PathVariable;
import org.springframework.web.bind.annotation.PostMapping;
import org.springframework.web.bind.annotation.RequestBody;
import org.springframework.web.bind.annotation.RestController;

import com.web.WebQrcode.entity.qrImgEntity;
import com.web.WebQrcode.service.dashboardService;

import jakarta.validation.Valid;

@RestController
public class dashboardControllerRest {

  private dashboardService dashboardService;

  private final Path cwd;

  @Autowired
  public dashboardControllerRest(dashboardService dashboardService) {
    this.cwd = Path.of(System.getProperty("user.dir"));
    this.dashboardService = dashboardService;
  }

  @PostMapping("/api/qr_img/generate")

  public String grImg(@Valid @RequestBody qrImgEntity qrImgEntity) {

    if (qrImgEntity.getValue_qrcode() == null || qrImgEntity.getValue_qrcode().isEmpty()) {
      System.out.println("Value kosong");
      return "redirect:/qr_data_is_empty";
    }
    if (qrImgEntity.getFormat() == null || qrImgEntity.getFormat().isEmpty()) {
      System.out.println("Format kosong");
      return "redirect:/qr_data_is_empty";
    }
    if (qrImgEntity.getFile_name() == null || qrImgEntity.getFile_name().isEmpty()) {
      System.out.println("file name kosong");
      return "redirect:/qr_data_is_empty";
    }

    System.out.println("data body : " + qrImgEntity.getValue_qrcode() + qrImgEntity.getFormat());
    this.dashboardService.runQrImg(qrImgEntity.getValue_qrcode(), qrImgEntity.getFormat(), qrImgEntity.getFile_name());

    return "redirect:/qr_img";
  }

  // agar tidak ada masalah nantik simmpan selain diresoucre
  @GetMapping("/qr-img-download/{fileName}")
  public ResponseEntity<Resource> getQrImg(@PathVariable String fileName) throws IOException {
    Path path = this.cwd.resolve("src/main/resources/static/qr").resolve(fileName);
    if (!Files.exists(path)) {
      System.out.println("File not found: " + path.toAbsolutePath());
      return ResponseEntity.notFound().build();
    }

    Resource resource = new UrlResource(path.toUri());
    return ResponseEntity.ok()
        .header(HttpHeaders.CONTENT_DISPOSITION, "attachment; filename=\"" + fileName + "\"")
        .body(resource);
  } //
    // @GetMapping("/api/qr_img/download")
    // public String grImgDownload() {
    //
    // return "gr_img";
    // }

}
