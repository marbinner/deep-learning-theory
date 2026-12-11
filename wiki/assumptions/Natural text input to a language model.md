---
type: assumption
axis: data
summary: The model reads natural text, either short sentences or sequences of up to 4,096 tokens drawn from a web-text corpus.
source: "[[sun2024massive]]"
locator: "Section 2"
review: draft
---

The inputs are natural text: short sentences for the illustrative measurements, and, for the measurements over a corpus, 100 sequences of 4,096 tokens each drawn from RedPajama. The condition fixes the kind of input and not its content, and a statement that holds under it may name the number of sequences it used in its own text.

```quote
Next, we identify the locations of massive activations within LLMs. For a comprehensive analysis, rather than using short sentences as inputs, we collect 100 sequences (each with 4,096 tokens) from RedPajama (Together Computer, 2023). We run LLMs on these 100 sequences and collect the hidden states from each layer.
```

## Remarks

- The source reports no filtering of the sequences beyond drawing them from RedPajama, and it turns off the prepended beginning-of-sequence token in these experiments (Appendix A.3).
- The condition is on the data alone. It says nothing about the model, and a vision transformer that reads images meets no part of it.
