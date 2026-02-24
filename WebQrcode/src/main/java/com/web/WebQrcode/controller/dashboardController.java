
package com.web.WebQrcode.controller;

import org.springframework.beans.factory.annotation.Autowired;
import org.springframework.stereotype.Controller;
import org.springframework.web.bind.annotation.GetMapping;
import org.springframework.web.bind.annotation.RequestMapping;

import com.web.WebQrcode.service.dashboardService;

import org.springframework.ui.Model;

/**
 * dashboardController
 */
@RequestMapping("/")
@Controller
public class dashboardController {

  // yang d buruhkan aja untuk kirim data ke user
  // Yang menerima data ada di dashboardControllerRest
  // dashboardService dashboardService;
  //
  // @Autowired
  // public dashboardController(dashboardService dashboardService) {
  // this.dashboardService = dashboardService;
  // }
  //
  @GetMapping("/")
  public String index(Model model) {
    model.addAttribute("title", "Dashboard");
    return "dashboard/index";
  }

  // halman untuk generate qrcode img
  @GetMapping("/gr_img")
  public String grImg(Model model) {
    model.addAttribute("title", "Generate QrCode");
    return "dashboard/gr_img";

  }

  @GetMapping("/gr_file")
  public String grFile(Model model) {
    model.addAttribute("title", "Generate QrCode");
    return "dashboard/qr_file";

  }

  @GetMapping("/about")
  public String about(Model model) {
    model.addAttribute("title", "About");
    return "dashboard/about";

  }

  // --- Other : NOt Found Page---
  @GetMapping("qr_data_is_empty")
  public String qrNotFound(Model model) {
    model.addAttribute("title", "Not Found");
    return "dashboard/qr_data_is_empty";
  }
}
