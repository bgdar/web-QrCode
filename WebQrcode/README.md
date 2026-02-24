<h1 align="center">
Web QrCode 
</h1>

> Used Java 25.0.1 , SpringBoot v4.0.2

### Depedency

- `Spring Web` : untuk spring boot web App
- `Thymeleaf` : untuk template engine
- `lombok` : untuk generate getter setter

````bash

# run di mode debug
mvn spring-boot:run ```
````

### Note

- jika ada poblem di production , cek bagaiman file **executable** qercode dan file qr yang di simpan di static dan di akses di statis
- file qrcode Saat server production, sebaiknya gunakan folder relatif terhadap working directory
