---
type: definition
kind: procedure
summary: Deterministic decoding that searches for the continuation with the highest likelihood under the language model, in practice by greedy search or beam search.
axis: algorithm
source: "[[holtzman2020curious]]"
locator: "Section 3, Maximization-based decoding"
review: draft
---

**Maximization-based decoding** is the deterministic decoding procedure that searches for the continuation with the highest likelihood under the language model, assuming that the model assigns higher probability to higher quality text. Because finding the globally most probable continuation is not tractable for recurrent language models or Transformers, common practice is to use beam search; greedy search is the special case that takes the most probable token at each step.

```quote
The most commonly used decoding objective, in particular for directed
generation, is maximization-based decoding.
Assuming that the model assigns higher probability to higher quality text, these decoding strategies search for the continuation with the highest likelihood.
Since finding the optimum argmax sequence from recurrent neural language models or Transformers is not tractable (Chen et al., 2018),
common practice is to use
beam search (Li et al., 2016b; Shen et al., 2017; Wiseman et al., 2017).
```

## Remarks

The source contrasts maximization-based decoding with stochastic decoding methods that sample from the predicted distribution (Section 3). It states that the choice is common for directed generation tasks such as translation, where output is tightly constrained by the input (Section 2.2).
