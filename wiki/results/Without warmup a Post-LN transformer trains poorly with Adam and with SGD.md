---
type: result
summary: In transformer pre-training with Adam, a linear warmup of the learning rate is essential — without it the Post-LN model reaches 8.45 BLEU on IWSLT 2014 German-English against around 34 with it — and the same holds for vanilla SGD.
rigor: empirical
provenance: published
source: "[[xiong2020layer]]"
locator: "Section 3.2"
about: ["[[Learning rate schedules and warmup]]"]
uses: ["[[Linear warmup]]", "[[Adam]]", "[[Stochastic gradient descent (definition)]]", "[[IWSLT 2014 German-English]]"]
architectures: ["[[Transformers]]"]
unreported: [data, target, initialization, objective, algorithm, regime]
review: draft
---

[[xiong2020layer]] train a Post-LN [[Transformers|transformer]] on [[IWSLT 2014 German-English]] with [[Adam]] and with vanilla [[Stochastic gradient descent (definition)|SGD]] — each run uses one of the two, not a mixture, and each is checked with and without a [[Linear warmup|linear warmup]] of the learning rate over $T_{\mathrm{warmup}}$ steps — and report:

- Without the warmup stage the model trained with Adam reaches only 8.45 BLEU; with it, around 34. The same trend appears in the validation loss curves.
- The result is not specific to Adam: the model trained with SGD is significantly worse than the one trained with Adam, but shows the same phenomenon — its BLEU score is just above zero in 15 epochs without the warmup stage.
- The optimization is sensitive to the length of the warmup: setting $T_{\mathrm{warmup}} = 500$ gives only 31.16 BLEU at a maximum learning rate of $5 \times 10^{-4}$ and 2.77 at $1 \times 10^{-3}$, against around 34 at the length the experiments use, $T_{\mathrm{warmup}} = 4000$.

```quote
First, we can see that for both optimizers, the learning rate warm-up stage is essential. Without the warm-up stage, the BLEU score of the model trained with Adam optimizer can only achieve 8.45. As a comparison, the model trained using the warm-up stage can achieve around 34 in terms of BLEU score. [...] The BLEU score is just above zero in 15 epochs without using the warm-up stage.
```

## Method

The experiments train Post-LN transformer models on IWSLT14 German-English with Adam and with vanilla SGD, each with and without the warmup stage, and measure validation loss and BLEU, recording the checkpoints every epoch; the paper reports the no-warmup SGD model as "just above zero in 15 epochs". The paper reports the learning-rate schedules and the sensitivity of the result to $T_{\mathrm{warmup}}$ in Section 3.2. The paper's account of why the warmup matters — that the scale of the gradients to the last FFN layer at initialization is of order $d\sqrt{\log d}$ and does not shrink with depth — is its Theorem 1; the paper connects this gradient scale to the need for careful learning-rate scheduling as a hypothesis, not as part of the theorem (Section 3.3, "The critical warm-up stage for Post-LN Transformer").

## Remarks

- The result is empirical: it is a measurement on one task and one model class, not a theorem about schedules.
- [[liu2020understanding]] attribute the need for warmup to the unstable adaptive learning rates in the early stage of training, and report that warmup has also been found useful for plain SGD; their Section 5.2 credits the account of Adam's early variance to RAdam ([[liu2020variance]]).
- The paper does not test what happens with a warmup that is too long, nor whether the same numbers hold on other tasks: its IWSLT14 and WMT14 runs keep the same warmup length of 4000 with the inverse square root scheduler, and its BERT experiments remove the warmup for the Pre-LN model, which trains faster — the 40% speed-up the paper reports there is a comparison between Pre-LN without warmup and Post-LN with it, not a test of a different warmup length for the same model.
- The BLEU scores are the paper's own; this note does not re-run the training.