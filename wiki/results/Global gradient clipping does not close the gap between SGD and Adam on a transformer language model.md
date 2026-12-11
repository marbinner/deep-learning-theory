---
type: result
summary: On a six-layer Transformer-XL trained on PTB, global gradient clipping speeds up SGD with momentum but leaves it far behind Adam, while coordinate-wise clipping brings it to about the level of Adam.
rigor: empirical
provenance: published
source: "[[zhang2020adaptive]]"
locator: "Section 5.1, Figure 3 and the observations after it"
assumes: ["[[Penn Treebank]]", "[[Stochastic gradient descent with momentum]]", "[[Adam]]"]
unreported: [initialization, objective]
architectures: ["[[Transformers]]"]
about: ["[[Why adaptive methods beat SGD on transformers]]"]
review: draft
---

On the word-level language-modelling task of [[Penn Treebank|PTB]], a six-layer [[Transformers|transformer]] trained with [[Stochastic gradient descent with momentum|SGD with momentum]] converges more slowly than the same model trained with [[Adam]]. Shortening the stochastic gradient to a fixed norm whenever it exceeds a threshold, that is, global gradient clipping, speeds SGD with momentum up but leaves a large gap to Adam. Clipping each coordinate separately, at a fixed threshold, brings SGD with momentum to about the level of Adam, and clipping each coordinate at a threshold that is an exponential moving average of the observed moment surpasses Adam in training loss.

```quote
From Figure 3(b), we can tell that global clipping (orange curve) indeed speeds up vanilla SGD but is still much worse compared to the ADAM baseline provided by the code base. After replacing global clipping with coordinate-wise clipping, we see that the performance is already comparable to the ADAM baseline. Finally, after using the moment estimation to determine the clipping threshold, we are able to achieve faster convergence than ADAM.
```

## Method

The model is a six-layer Transformer-XL with the architecture of the source's base configuration, trained on PTB with a maximum target length of 128, using the authors' public code with the number of layers of the base model replaced by six (Section 5.1). The comparison is of training loss curves against the Adam baseline of that code (Section 5.1). The paper reports the curves rather than final numbers for the PTB run.

## Remarks

- The statement is about loss on PTB, not about test accuracy on a downstream task, and about a six-layer model, not the BERT sizes of the paper's later tables.
- The result does not say that clipping is useless: it says that the global form helps and does not close the gap. The source's own conclusion is that coordinate-wise scaling, and not the shortening of the norm alone, is what brings SGD to Adam.
- The heavy-tailed-noise account that motivates clipping in the source is a separate statement, [[Clipped stochastic gradient descent converges under heavy-tailed noise]]; this observation does not test whether the noise of this transformer is heavy-tailed.
- The source's text places the PTB result in Figure 3(b), while the figure's caption calls 3(b) the BERTbase pretraining loss and 3(a) the Transformer-XL model; this note follows the text of Section 5.1, where the observations quoted above are made of the Transformer-XL run.
- The comparison does not report the learning-rate search or vary the batch size; the source reports extensive tuning for its later BERT experiment (Section 5.2), and [[sreckovic2025batch]] reports that the batch size changes the gap strongly.