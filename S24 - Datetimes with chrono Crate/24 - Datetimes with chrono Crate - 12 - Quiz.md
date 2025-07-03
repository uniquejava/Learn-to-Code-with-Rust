What is the Rust community's popular crate for working with datetimes?

`timeless`
! `chrono`
`clock`
`time.rs`

---

Which of the following `chrono` types includes date, time, and timezone information?

`NaiveDate`
`NaiveTime`
`TimeDelta`
! `DateTime`

---

The `new` constructor for the `NaiveDateTime` struct accepts what arguments?

A `DateTime`
A `TimeDelta`
! A `NaiveDate` and a `NaiveTime`
A time string with a format string

---

What struct and function can provide the current time on the computer?

`Time::now`
! `Local::now`
`TimeDelta::now`
`Current::time`

---

What's wrong with the following code?

```rust
use chrono::{NaiveDate, TimeDelta};

fn main() {
    let millennium = NaiveDate::from_ymd_opt(2000, 1, 1).unwrap();
    println!("{}", millennium.add(TimeDelta::days(5)));
}

```

! The `std::ops::Add` trait needs to be in scope to call the `add` method.
The code will error because the values provided to `from_ymd_opt`function aren't valid.
The `TimeDelta` struct does not support a `days` function.
There's nothing wrong with the code.

---

What does this time string indicate?

```
"%d-%b-%Y
```

Day of week, numeric month name, 4-digit year
Day of the year, numeric month name, 2-digit year
Day of month, abbreviated month name, 2-digit year
! Day of month, abbreviated month name, full 4-digit year

---

What is the "standard" timezone that others are relative to?

New York Time (NYCT)
! Coordinated Universal Time (UTC)
Greenwich Mean Time (GMT)
Turkey Time (TRT)

---

What crate adds additional functionality for converting and working with various timezones?

! `chrono_tz`
`chrono_timezone`
`chrome_extra_time`
`chrono_lz`

---

What prefix do structs that do not store timezone information start with?

`Light`
`Timeless`
`MinusTimeZone`
! `Naive`

---

Which of the following format strings correctly parses the string `"15-Apr-2024"` into a `NaiveDate`?

```rust
use chrono::NaiveDate;

let date = NaiveDate::parse_from_str("15-Apr-2024", ___).unwrap();
```

`"%Y-%m-%d"`  
`"%d-%m-%Y"`  
`"%b-%d-%Y"`  
! `"%d-%b-%Y"`
