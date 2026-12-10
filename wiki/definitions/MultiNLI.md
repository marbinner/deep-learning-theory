---
type: definition
kind: object
axis: [data, target]
summary: The matched validation set of the inference task that the paper lists as part of the GLUE benchmark under the name MNLI, and calls MultiNLI in its tables.
source: "[[hu2021lora]]"
locator: "Appendix C and Table 4"
review: draft
---

**MultiNLI** is the matched validation set of the inference task that the paper lists as part of the GLUE benchmark under the name MNLI (Williams et al., 2018), and calls MultiNLI in its tables. The paper reports validation accuracy on the matched set.

```quote
GLUE Benchmark is a wide-ranging collection of natural language understanding tasks. It includes MNLI (inference, Williams et al. (2018)), SST-2 (sentiment analysis, Socher et al. (2013)), MRPC (paraphrase detection, Dolan & Brockett (2005)), CoLA (linguistic acceptability, Warstadt et al. (2018)), QNLI (inference, Rajpurkar et al. (2018)) [...]
```

## Remarks

- The paper calls the dataset both MNLI and MultiNLI; Table 5 and Table 6 report validation accuracy on MultiNLI, and Table 4 says MultiNLI-matched.
- The passage does not describe the examples or give the size of the dataset; the paper reports no such details for it in the sections read.
