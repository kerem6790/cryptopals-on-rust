// Hex -> Base64 dönüştürücü

const BASE64_ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

fn hex_to_bytes(hex: &str) -> Vec<u8> {
    // Boş bir byte dizisi oluşturuyoruz
    let mut bytes = Vec::new();

    // Hex string'i 2 karakterlik parçalara ayır (
    for i in (0..hex.len()).step_by(2) {
        // Her 2 karakteri al ve 16'lık tabanda byte'a çevir
        let byte = u8::from_str_radix(&hex[i..i+2], 16).unwrap();
        bytes.push(byte);
    }

    bytes
}

fn base64_encode(bytes: &[u8]) -> String {
    // Base64 çıktısını tutacak string
    let mut encoded = String::new();

    // Byte'ları 3'erli gruplar halinde adlim 
    for chunk in bytes.chunks(3) {
        let b0 = chunk[0];
        let b1 = *chunk.get(1).unwrap_or(&0); // 2. byte yoksa 0 koy
        let b2 = *chunk.get(2).unwrap_or(&0); // 3. byte yoksa 0 koy

        // 3 byte'ı 24 bitlik tek bir sayıya çeviriyoruz
        // GPT buraya yardım etti azck 😅 
        let block = ((b0 as u32) << 16) | ((b1 as u32) << 8) | b2 as u32;

        // Her 6 bit'i bir Base64 karakterine dönüştür
        encoded.push(BASE64_ALPHABET[((block >> 18) & 0x3F) as usize] as char);
        encoded.push(BASE64_ALPHABET[((block >> 12) & 0x3F) as usize] as char);

        // Eğer 2. byte varsa 3. karakteri yaz, yoksa '=' koy
        encoded.push(if chunk.len() > 1 {
            BASE64_ALPHABET[((block >> 6) & 0x3F) as usize] as char
        } else { '=' });

        // Eğer 3. byte varsa 4. karakteri yaz, yoksa '=' koy
        encoded.push(if chunk.len() > 2 {
            BASE64_ALPHABET[(block & 0x3F) as usize] as char
        } else { '=' });
    }

    encoded
}

fn main() {
    // Hex input (örnek : Cryptopals 1. challenge)
    let hex = "49276d206b696c6c696e6720796f757220627261696e206c696b65206120706f69736f6e6f7573206d757368726f6f6d";

    // Hex -> bytes -> base64
    let bytes = hex_to_bytes(hex);
    let base64 = base64_encode(&bytes);

    // Sonucu yazdır
    println!("{}", base64);
}