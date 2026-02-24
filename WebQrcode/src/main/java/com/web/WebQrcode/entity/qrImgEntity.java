
package com.web.WebQrcode.entity;

import com.fasterxml.jackson.annotation.JsonProperty;

public class qrImgEntity {

  private String value_qrcode;
  private String format;
  @JsonProperty("file_name")
  private String file_name;

  public qrImgEntity() {
  }

  public String getValue_qrcode() {
    return value_qrcode;
  }

  public void setValue_qrcode(String value_qrcode) {
    this.value_qrcode = value_qrcode;
  }

  public String getFormat() {
    return format;
  }

  public void setFormat(String format) {
    this.format = format;
  }

  public String getFile_name() {
    return file_name;
  }

  public void setFile_name(String name) {
    this.file_name = name;
  }
}
