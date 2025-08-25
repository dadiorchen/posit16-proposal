# Use Posit16 + exponent to express number in RRIV system

## Terminology

### Posit

https://en.wikipedia.org/wiki/Unum_(number_format)#Posit_(Type_III_Unum)

### Posit16

16 bits posit number format.

## The idea

The Posit16 has a much bigger number range then float16 (IEEE 754 half precision) and a better precision (4 significance digits) around 1, so we use a exponent setting to adjust the number to move it close to 1, then we get: enough precision for the range of number that we care about, and still get the big enough range for possible sensor value (for those cases that the sensor value is big).

For example, for number 111.1, convert to 1.111 * 10^2, and use LoRaWan to transmit the 1.111, and use special way to decide the exponent (2 here) between the client and server.

In this way, we can reach to 4 significance digits, and enough number range for different sensor and different environment cases.

About the way to decide the exponent, there might be two possible ways:

1. Use the device initial configuration to set the exponent for each device, and sync it to cloud.

2. Use the FPort field of LoraWan protocol: because FPort is 1 byte, we can use 4 bits for the exponent, which can reach to 10^16, and the left bits can be used for the codec version, 16 type/version of codec (need to minus 1-2 preserved value by LoRaWan) is big enough considering the upgrade frequency  and the oldest device we have in the field)

## Why don't use float16's fraction bits + exponent directly

Another way is we use normal float16 or just the fraction bits of float16 + exponent to express the number, and save the exponent in settings. But the problem is in this way, we can not express a sensor which has big value range, for example: from 0 to 1000000, we can not express this! Posit16 solution can solve this problem, check the test below: [Use Posit16 + exponent to express number](#use-posit16--exponent-to-express-number)

## Test

The code is in `src/main.rs`.

### Check the precision of Posit16 around 1.

For number: 1.1111111111111111111111111111111;

Rust f64 can express: 1.1111111111111112;

Posit16 can express: 1.111083984375 (the text printed here is converted back to f64 to display)

So Posit16 can handle about 4 significant digits.

### Check the range of the Posit16

Max: 268435456, min: -268435456

But according to the wikipedia, it's about: 2^56 = 7.2 * 10^16, so there might be something I need to dig into.

### Check the precision of float16 for big num

For number: 1111111.1;

Posit16 is: 1048576

So for big number, the precision is not good.

### Use Posit16 + exponent to express number

For number: 1111111.1;

Set exponent = 6;

Then we can express the number as: 1.1111111 * 10^6

Posit16 is: 1.111083984375

Recover to: 1111083.984375

When the number drop down to 0;

The Posit16 is: 0

Recover to: 0

When the number is 11.1:

The Posit16 is: 0.000010967254638671875

Recover to: 10.967254638671875

**Conclusion**: The exponent setting is like a magnifying glass, we can set it to the place that we want to zoom into and get a better precision. For different device, we set exponent to the part that we care most about and get a good precision.


