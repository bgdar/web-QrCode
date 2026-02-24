
package com.web.WebQrcode.event;

import org.springframework.context.ApplicationEvent;

import lombok.Getter;

public class grImg extends ApplicationEvent {

  // halman untuk generate qrcode img
  @Getter
  private String path_grcode;
  private String value_qrcode;

  public grImg(Object source, String path_grcode, String value_qrcode) {
    super(source);
    this.path_grcode = path_grcode;
    this.value_qrcode = value_qrcode;
  }

}
