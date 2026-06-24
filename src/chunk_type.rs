#![allow(warnings)]

use std::fmt;
use std::str::FromStr;
use std::convert::TryFrom;
use std::fmt::Display;

#[derive(Debug)]
pub struct ChunkType{
    critical_ancillary_bit: u8,
    public_private_bit: u8,
    uppercase_bit: u8,
    safe_unsafe: u8
}


impl TryFrom<[u8; 4]> for ChunkType{

    type Error = &'static str;

    fn try_from(arr: [u8; 4]) -> Result<Self, Self::Error>{
        let arr_len = arr.len();

        if arr_len != 4{
            Err("try_from error")
        }
        else{
        Ok(ChunkType {
                    critical_ancillary_bit: arr[0],
                    public_private_bit: arr[1],
                    uppercase_bit: arr[2],
                    safe_unsafe: arr[3],
        })

        }

    }


}





impl FromStr for ChunkType{

    type Err = &'static str;
    
    fn from_str(s: &str) -> Result<Self, Self::Err>{
        let arr = s.as_bytes();
        for byte in arr.iter(){
            if ((b'a'..b'z').contains(&byte)) || ((b'A'..b'Z').contains(&byte)){ //here we check that the current character is a letter
                println!("letter");
                
            }
            else{
                return Err("JUST FOR TEST ERR");
            }
        }

        Ok(ChunkType {
                    critical_ancillary_bit: arr[0],
                    public_private_bit: arr[1],
                    uppercase_bit: arr[2],
                    safe_unsafe: arr[3],
        })

        
    }


}


impl fmt::Display for ChunkType{
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result{
        write!(
            f,

            "(
            critical_ancillary_bit: {},
            public_private_bit: {},
            uppercase_bit: {},
            safe_unsafe: {}
            
            )",
            self.critical_ancillary_bit.to_string(),
            self.public_private_bit.to_string(),
            self.uppercase_bit.to_string(),
            self.safe_unsafe.to_string()
        )
    }
}


impl PartialEq for ChunkType{
    fn eq(&self, other: &Self) -> bool{
        if self.critical_ancillary_bit == other.critical_ancillary_bit &&
            self.public_private_bit == other.public_private_bit &&
            self.uppercase_bit == other.uppercase_bit &&
            self.safe_unsafe == other.safe_unsafe{
                true
            }
            else{
                false
            }
    }
}

impl ChunkType{
    pub fn bytes(&self) -> [u8; 4]{
        [
            self.critical_ancillary_bit,
            self.public_private_bit,
            self.uppercase_bit,
            self.safe_unsafe
        ]
    }

    fn is_valid(&self) -> bool{
        if ((b'A'..b'Z').contains(&self.uppercase_bit)){
            true
        }
        else{
            false
        }
    }

    fn is_critical(&self) -> bool{
        if ((b'A'..b'Z').contains(&self.critical_ancillary_bit)){
            true
        }
        else{
            false
        }
    }

    fn is_public(&self) -> bool{
        if ((b'A'..b'Z').contains(&self.public_private_bit)){
            true
        }
        else{
            false
        }
    }

    fn is_reserved_bit_valid(&self) -> bool{
        
        if ((b'A'..b'Z').contains(&self.uppercase_bit)){
            true
        }
        else{
            false
        }
    }

    fn is_safe_to_copy(&self) -> bool{

        if ((b'A'..b'Z').contains(&self.safe_unsafe)){
            false
        }
        else{
            true
        }   

    }
    pub fn new(bytes: [u8; 4]) -> Self {
        ChunkType {
            critical_ancillary_bit: bytes[0],
            public_private_bit: bytes[1],
            uppercase_bit: bytes[2],
            safe_unsafe: bytes[3],
        }
    }

}



// fn main() {
//     // let _: Result<ChunkType, _> = "RuSt".parse(); for testing fromstr

//     //     let ct = ChunkType {
//     //     critical_ancillary_bit: 2,
//     //     public_private_bit: 3,
//     //     uppercase_bit: 1,
//     //     safe_unsafe: 5,
//     // };

//     // println!("{}", ct);

//     let arr = [82, 117, 83, 116];

//     let ct = ChunkType::try_from(arr);

//     match ct {
//         Ok(c) => println!("{}", c),
//         Err(e) => println!("Error: {}", e),
//     }
// }




#[allow(unused_variables)]
fn main() {
#[cfg(test)]
mod tests {
    use super::*;
    use std::convert::TryFrom;
    use std::str::FromStr;

    #[test]
    pub fn test_chunk_type_from_bytes() {
        let expected = [82, 117, 83, 116];
        let actual = ChunkType::try_from([82, 117, 83, 116]).unwrap();

        assert_eq!(expected, actual.bytes());
    }

    #[test]
    pub fn test_chunk_type_from_str() {
        let expected = ChunkType::try_from([82, 117, 83, 116]).unwrap();
        let actual = ChunkType::from_str("RuSt").unwrap();
        assert_eq!(expected, actual);
    }

    #[test]
    pub fn test_chunk_type_is_critical() {
        let chunk = ChunkType::from_str("RuSt").unwrap();
        assert!(chunk.is_critical());
    }

    #[test]
    pub fn test_chunk_type_is_not_critical() {
        let chunk = ChunkType::from_str("ruSt").unwrap();
        assert!(!chunk.is_critical());
    }

    #[test]
    pub fn test_chunk_type_is_public() {
        let chunk = ChunkType::from_str("RUSt").unwrap();
        assert!(chunk.is_public());
    }

    #[test]
    pub fn test_chunk_type_is_not_public() {
        let chunk = ChunkType::from_str("RuSt").unwrap();
        assert!(!chunk.is_public());
    }

    #[test]
    pub fn test_chunk_type_is_reserved_bit_valid() {
        let chunk = ChunkType::from_str("RuSt").unwrap();
        assert!(chunk.is_reserved_bit_valid());
    }

    #[test]
    pub fn test_chunk_type_is_reserved_bit_invalid() {
        let chunk = ChunkType::from_str("Rust").unwrap();
        assert!(!chunk.is_reserved_bit_valid());
    }

    #[test]
    pub fn test_chunk_type_is_safe_to_copy() {
        let chunk = ChunkType::from_str("RuSt").unwrap();
        assert!(chunk.is_safe_to_copy());
    }

    #[test]
    pub fn test_chunk_type_is_unsafe_to_copy() {
        let chunk = ChunkType::from_str("RuST").unwrap();
        assert!(!chunk.is_safe_to_copy());
    }

    #[test]
    pub fn test_valid_chunk_is_valid() {
        let chunk = ChunkType::from_str("RuSt").unwrap();
        assert!(chunk.is_valid());
    }

    #[test]
    pub fn test_invalid_chunk_is_valid() {
        let chunk = ChunkType::from_str("Rust").unwrap();
        assert!(!chunk.is_valid());

        let chunk = ChunkType::from_str("Ru1t");
        assert!(chunk.is_err());
    }

    #[test]
    pub fn test_chunk_type_string() {
        let chunk = ChunkType::from_str("RuSt").unwrap();
        assert_eq!(&chunk.to_string(), "RuSt");
    }

    #[test]
    pub fn test_chunk_type_trait_impls() {
        let chunk_type_1: ChunkType = TryFrom::try_from([82, 117, 83, 116]).unwrap();
        let chunk_type_2: ChunkType = FromStr::from_str("RuSt").unwrap();
        let _chunk_string = format!("{}", chunk_type_1);
        let _are_chunks_equal = chunk_type_1 == chunk_type_2;
    }
}
}
