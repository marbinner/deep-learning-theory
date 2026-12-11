---
type: definition
kind: object
axis: [data, target]
summary: The dataset of the inference task that the paper lists as part of the GLUE benchmark under the name MNLI, which it calls MNLI in Table 2 and MultiNLI or MultiNLI-matched in Tables 4 to 6; the paper reports validation accuracy on it.
source: "[[hu2021lora]]"
locator: "Appendix C; Appendix F.3; Tables 2, 4, 5 and 6"
review: draft
---

**MultiNLI** is the dataset of the inference task that the paper lists as part of the [[GLUE]] benchmark under the name MNLI (Williams et al., 2018); the paper calls it MNLI in Table 2, MultiNLI-matched in Table 4 and MultiNLI in Tables 5 and 6, and reports validation accuracy on MultiNLI-matched (Table 4) and on MultiNLI (Tables 5 and 6).

```quote
GLUE Benchmark is a wide-ranging collection of natural language understanding tasks. It includes MNLI (inference, Williams et al. (2018)), SST-2 (sentiment analysis, Socher et al. (2013)), MRPC (paraphrase detection, Dolan & Brockett (2005)), CoLA (linguistic acceptability, Warstadt et al. (2018)), QNLI (inference, Rajpurkar et al. (2018)) [...]
```

## Remarks

- The paper calls the dataset both MNLI and MultiNLI; Table 5 and Table 6 report validation accuracy on MultiNLI, and Table 4 says MultiNLI-matched.
- The passage does not describe the examples or give the size of the dataset; Appendix F.3 gives 392K training examples for MNLI(m).
