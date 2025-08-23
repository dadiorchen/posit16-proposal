use softposit::{P16E1, P32E2};

fn main() {
    println!("Testing P16E1 number range:");
    
    // Find the maximum positive value
    let max_bits: u16 = 0x7FFF; // All bits except sign bit set to 1
    let max_value = P16E1::from_bits(max_bits);
    println!("Maximum positive value: {}", max_value);
    println!("Maximum positive value as f32: {}", max_value.to_f32());
    
    // Find the minimum positive value (closest to zero)
    let min_pos_bits: u16 = 0x0001; // Smallest positive representation
    let min_pos_value = P16E1::from_bits(min_pos_bits);
    println!("Minimum positive value: {}", min_pos_value);
    println!("Minimum positive value as f32: {}", min_pos_value.to_f32());
    
    // Find the maximum negative value (closest to zero)
    let max_neg_bits: u16 = 0xFFFF; // Two's complement of 0x0001
    let max_neg_value = P16E1::from_bits(max_neg_bits);
    println!("Maximum negative value: {}", max_neg_value);
    println!("Maximum negative value as f32: {}", max_neg_value.to_f32());
    
    // Find the minimum negative value
    let min_neg_bits: u16 = 0x8001; // Sign bit and smallest magnitude
    let min_neg_value = P16E1::from_bits(min_neg_bits);
    println!("Minimum negative value: {}", min_neg_value);
    println!("Minimum negative value as f32: {}", min_neg_value.to_f32());
    
    // Check special values
    let zero = P16E1::from_bits(0x0000);
    println!("Zero: {}", zero);
    
    let nar = P16E1::from_bits(0x8000); // Not-a-Real (NaR)
    println!("NaR (Not-a-Real): {}", nar);
    
    // Comparison with IEEE 754 half-precision floating point (Float16)
    println!("\nComparison with IEEE 754 half-precision floating point (Float16):");
    println!("--------------------------------------------------------------");
    println!("                      | P16E1                | Float16");
    println!("--------------------------------------------------------------");
    println!("Max positive value    | {:.8e}      | {:.8e}", max_value.to_f32(), 65504.0);
    println!("Min positive value    | {:.8e}      | {:.8e}", min_pos_value.to_f32(), 5.96e-8);
    println!("Max negative value    | {:.8e}      | {:.8e}", max_neg_value.to_f32(), -5.96e-8);
    println!("Min negative value    | {:.8e}      | {:.8e}", min_neg_value.to_f32(), -65504.0);
    println!("Special values        | Zero, NaR            | +0, -0, +Inf, -Inf, NaN");
    println!("Precision near 1      | Higher               | Lower");
    println!("Dynamic range         | ~17 orders of mag.   | ~12 orders of mag.");
    println!("--------------------------------------------------------------");
    
    // Values around 1.0 to demonstrate precision
    println!("\nPrecision comparison around 1.0:");
    let one = P16E1::from_f32(1.0);
    let next_after_one = P16E1::from_bits(P16E1::from_f32(1.0).to_bits() + 1);
    println!("P16E1: Smallest step after 1.0 = {}", next_after_one.to_f32() - 1.0);
    println!("Float16: Smallest step after 1.0 = 0.0001220703125 (2^-13)");

    let number1: f64 = 1.1111111111111111111111111111111;
    let p16e1_number1 = P32E2::from_f64(number1);
    let f32_number1 = number1 as f32;
    println!("f64 of number1: {}", number1);
    println!("f32 of number1: {}", f32_number1);
    println!("P16E1 of number1: {}", p16e1_number1);

    let number2: f64 = 11111111111111.1;
    let p32e2_number2 = P32E2::from_f64(number2);
    let f32_number2 = number2 as f32;
    println!("f64 of number2: {}", number2);
    println!("f32 of number2: {}", f32_number2);
    println!("P32E2 of number2: {}", p32e2_number2);
    let offset = 10000000000000.0;
    let number2_wth_offset = number2 / offset;
    println!("make number2 to close to 1: {}", number2_wth_offset);
    let p32e2_number2_wth_offset = P32E2::from_f64(number2_wth_offset);
    println!("P32E2 of number2_wth_offset: {}", p32e2_number2_wth_offset);
    println!("P32E2 remove offset: {}", p32e2_number2_wth_offset.to_f64() * offset);
    let f32_number2_with_offset = number2_wth_offset as f32;
    println!("f32 of number2_with_offset: {}", f32_number2_with_offset);
    println!("f32 remove offset: {}", f32_number2_with_offset as f64 * offset);

    let value: f64 = 123456789.0;
    let offset_2 = 10000000.0;
    let value_wth_offset = value / offset_2;
    let p16e1_value_with_offset = P16E1::from_f64(value_wth_offset);
    println!("original value: {}", value);
    println!("P16E1 of value_with_offset: {}", p16e1_value_with_offset);
    println!("P16E1 remove offset: {}", p16e1_value_with_offset.to_f64() * offset_2);

    let number3: f64 = 1.1111111111111111111111111111111;
    let p16e1_number3 = P16E1::from_f64(number3);
    println!("original of number3: {}", number3);
    println!("P16E1 of number3: {}", p16e1_number3);
}
