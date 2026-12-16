---
type: assumption
summary: The numbers in the prompt are written with a separator character every three digits counted from the right, which forces the tokenizer to segment each number right-to-left into chunks of three digits.
axis: data
source: "[[singh2024tokenization]]"
locator: "Section 2.2"
review: draft
---

The numbers of a [[Decimal addition task|decimal addition]] instance are written with a separator character every three digits counted from the right — $8302080$ as `8,302,080` — and the separator character is not part of any number token of the tokenizer, so the tokenizer segments each number right-to-left into chunks of three digits. The condition fixes the segmentation of the digits of the operands and of the answer, not the arithmetic of the instance.

```quote
To force the model to use R2L tokenization for numbers, we add commas every 3-digits from the right (see Figure 1). Since the tokenizer doesn't contain any tokens with numbers and commas, the commas get tokenized separately, effectively enforcing a different segmentation of digits.
```

## Remarks

- The condition fixes the segmentation of the digits, which is what the source varies; it says nothing about the order in which the operands are written within the prompt or about the model. The source writes the numbers most significant digit first in both conditions and varies only where the token boundaries fall.
- The separator character itself is not what the condition is about. The source reports that the model is largely agnostic to the separator used — it repeats the same experiment with spaces, dots, dollar signs and hash signs — and reads the effect as coming from the direction of the segmentation, not from the comma ([[singh2024tokenization]], Section 3.2).
- The source runs two further conditions around this one, and reads them as ruling out two accounts of its effect: separators other than the comma within the right-to-left case itself (Section 3.2), and extra tokens added to the left-to-right case — separators that enforce left-to-right tokenization, and one or two spaces before and after the operators (Section 3.3). Neither condition is one the results on this page hold under; the separator control varies the separator inside the right-to-left condition, and the thinking-token control varies the left-to-right case.
