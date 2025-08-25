use softposit::{P16E1, P32E2};
fn main() {
    {
        println!("Max P16E1 number: {}", P16E1::MAX);
        println!("Min P16E1 number: {}", P16E1::MIN);
    }

    {
        let number: f64 = 1.1111111111111111111111111111111;
        let p16e1_number = P16E1::from_f64(number);
        println!("original of number: {}", number);
        println!("P16E1 of number: {}", p16e1_number);
    }

    {
        let big_number = 1111111.1;
        println!("big_number: {}", big_number);
        let p16e1_big_number = P16E1::from_f64(big_number);
        println!("P16E1 of big_number: {}", p16e1_big_number);
    }

    {
        let number = 1111111.1;
        println!("big number: {}", number);
        let exponent = (10 as i32).pow(6 as u32);
        let p16e1_number = P16E1::from_f64(number / exponent as f64);
        println!("P16E1 of big number with exponent: {}", p16e1_number);
        println!("P16E1 of big number removed exponent: {}", p16e1_number.to_f64() * exponent as f64);
    }
    
    {
        let number = 0.0;
        println!("number near to 0: {}", number);
        let exponent = (10 as i32).pow(6 as u32);
        let p16e1_number = P16E1::from_f64(number / exponent as f64);
        println!("P16E1 of number with exponent: {}", p16e1_number);
        println!("P16E1 of number removed exponent: {}", p16e1_number.to_f64() * exponent as f64);
    }

    {
        let number = 11.1;
        println!("number near to 0: {}", number);
        let exponent = (10 as i32).pow(6 as u32);
        let p16e1_number = P16E1::from_f64(number / exponent as f64);
        println!("P16E1 of number with exponent: {}", p16e1_number);
        println!("P16E1 of number removed exponent: {}", p16e1_number.to_f64() * exponent as f64);
    }

}
