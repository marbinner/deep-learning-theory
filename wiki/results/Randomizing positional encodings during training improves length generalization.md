---
type: result
summary: Sampling the positions of the whole batch at random from a range far beyond the test length raises a transformer's accuracy on longer algorithmic tasks by 12% on average.
rigor: empirical
provenance: published
source: "[[ruoss2023randomized]]"
locator: "Sections 3 and 4, Table 1 and Figure 2"
assumes: ["[[Training on shorter sequences than the test sequences]]", "[[Algorithmic reasoning tasks]]", "[[Adam]]"]
architectures: ["[[Transformers]]"]
shows: ["[[Length generalization (definition)]]"]
unreported: [initialization, objective]
review: draft
---

Take a transformer trained on [[algorithmic reasoning tasks]] on sequences of up to 40 tokens, and at each training step replace the positions of the whole batch by one ordered set of positions sampled uniformly from a range that extends to a maximum position far beyond the longest test sequence. On 15 tasks, tested on sequences of 41 to 500 tokens, the randomized encodings raise the average test accuracy over all unseen lengths by 12.0%, and by up to 43.5% on one task, against the same encodings without randomization; the randomized relative encoding solves tasks that the standard relative encoding does not, such as reversing a string and finding a missing duplicate (Sections 3 and 4, Table 1 of [[ruoss2023randomized]]). The source reports that in-domain accuracy is largely unchanged and that training on short sequences with randomized positions reaches above 90% accuracy about 35.4 times faster than training the standard encoding on long sequences.

```quote
Our large-scale empirical evaluation of $6000$ models across $15$ algorithmic reasoning tasks shows that our method allows Transformers to generalize to sequences of unseen length (increasing test accuracy by $12.0\%$ on average).
```

## Method

The model is an encoder-only transformer of the original kind with 5 blocks of 8 heads and a model dimension of 64, about 249,000 parameters, trained for 2,000,000 steps at a batch size of 128 with Adam, gradient clipping, and one of three learning rates. The positions are subsampled once per batch, not once per sequence (Section 3). For each task and encoding, 10 initialization seeds are run and the accuracy is maximized over seeds and learning rates; the test accuracy is a single batch of 500 examples at each length from 41 to 500. The maximum position of the sampled range is 2048. The tasks are the 15 of the benchmark of Delétang et al., grouped by the Chomsky hierarchy (Appendix A).

## Remarks

- The method is applied on top of each encoding, including the sinusoidal, relative, ALiBi, rotary and learned encodings, and the randomized versions are compared with the unrandomized ones.
- The loss is not named in the paper, and the model reads a padded input and outputs the whole answer at once rather than generating it token by token (Section 4), so the objective is listed as unreported.
- The method needs the maximum test length to be known in advance, since the sampled range must extend beyond it, and the paper says a range much larger than the training and test lengths is unlikely to work (Section 3, Limitations).
- The initialization scheme is not reported, so it is listed as unreported.
