# Algodit

Tek kullanıcılı, kişisel masaüstü programı: Rust, GPUI (`gpui-kit`), PostgreSQL.

- **Sade tut.** Gereksiz teknoloji, soyutlama ve süreç yok. Global kurallardaki TDD, %80 kapsam ve ajan döngüsü bu repoda uygulanmaz. Test yalnızca saf hesaplara yazılır: sayaç, mola, puan, şifreleme.
- **README her aşamada güncellenir.** Davranış değiştiyse README de aynı işte değişir.
- `crates/core` GPUI'yi bilmez. Ekran kodu ham renk yazmaz, `theme::Roles` kullanır.
- Commit atmadan, imza kimliği kullanmadan ve bir şey silmeden önce sor.
