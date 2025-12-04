# String Length Analysis Findings

Based on running `cargo run --release`, here are the key findings about fractional index string lengths for different insertion patterns:

## Summary Table

| Scenario | Min Length | Max Length | Avg Length | Notes |
|----------|-----------|-----------|-----------|-------|
| Beginning Insertions | 2 | 18 | 10.82 | Grows steadily every ~128 insertions |
| End Insertions | 2 | 18 | 10.88 | Similar growth pattern to beginning |
| Middle (same position) | 2 | 20 | 12.81 | Worst case - grows fastest |
| Random Insertions | 2 | 8 | 4.34 | Best case - most efficient |
| Excel Simulation (70/20/10) | 2 | 14 | 7.73 | Realistic usage pattern |

## Key Insights for Excel-like Applications

### 1. String Length Growth Pattern
After 1000 insertions:
- **Beginning**: Lengths grow in steps, with distribution across 2-18 characters
- **End**: Similar to beginning, reaches 18 characters
- **Middle**: Worst case at 20 characters when repeatedly inserting at same position
- **Random**: Most efficient at only 8 characters max
- **Excel simulation**: Moderate at 14 characters

### 2. Length Distribution

**Excel Simulation (Most Realistic)**:
- 26.7% are 4 characters
- 23.6% are 6 characters
- 15.0% are 8 characters
- Only 7.8% reach 14 characters

This shows that most fractional indices remain compact even after 1000 operations.

### 3. Growth Rate

The string length grows approximately every 128 insertions at the same position:
- Indices 1-128: 4 characters
- Indices 129-256: 6 characters
- Indices 257-384: 8 characters
- And so on...

This is predictable and manageable for database storage.

## Recommendations for Excel-like Row Management

1. **Storage**: Plan for average 8-10 character strings in realistic usage
2. **Worst Case**: Budget for up to 20 characters if users might insert repeatedly at the same position
3. **Performance**: Random and realistic patterns stay very efficient (under 8 characters on average)
4. **String vs Binary**: These hex string lengths are 2x the byte length (divide by 2 for actual storage)

## Example Values

**After 1000 beginning insertions:**
```
First indices: 000000000000001880, 000000000000001980, ...
Last indices:  7c80, 7d80, 7e80, 7f80, 80
```

**After 1000 end insertions:**
```
First indices: 80, 8180, 8280, 8380, 8480, ...
Last indices:  ffffffffffffffeb80, ffffffffffffffec80, ...
```

**Realistic Excel usage (after 1000 operations):**
- Most indices: 4-8 characters
- Example values: `8180`, `8a80`, `cf80`
- Final value: `ffffffffffcc80` (14 characters)

## Conclusion

For Excel-like applications with the realistic 70/20/10 distribution:
- Average string length: **~8 characters** after 1000 operations
- Max string length: **14 characters** after 1000 operations
- Storage is very efficient and predictable
- No exponential growth - linear and manageable
