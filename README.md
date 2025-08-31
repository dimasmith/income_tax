# Income Tax

The `income_tax` is a simplistic library to handle basic monetary amounts,
incomes, and taxes.

> [!IMPORTANT] _Not suitable for production!_
> Library uses built-in floating point numbers which are not accurate enough
> to be used in the financial area.

## Why

I have a few small libraries and utilities to support my financial operations.
Those tools uses amounts and monetary values. Right now every library must
define its own set of value objects. I want to avoid repetition and reuse
common types where it is practical.
