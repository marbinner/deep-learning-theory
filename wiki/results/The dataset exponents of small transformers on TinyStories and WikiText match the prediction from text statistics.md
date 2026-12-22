---
type: result
summary: "For transformers of 98 to 600 million parameters, the loss falls with the number of training tokens at exponents that agree with 0.185 on TinyStories and 0.141 on WikiText, the values computed from entropy and correlation decay."
rigor: empirical
provenance: published
source: "[[cagnetta2026deriving]]"
locator: "Section 4, Figs. 1 to 6; Appendices C and E"
assumes: ["[[Cross-entropy of the next token]]", "[[Text of TinyStories or WikiText-103 in a vocabulary of 8192 tokens]]", "[[AdamW]]"]
uses: ["[[TinyStories]]", "[[WikiText-103]]", "[[Power-law scaling of the test loss]]"]
shows: ["[[Neural scaling laws]]"]
quantity: ["[[Population risk]]"]
architectures: ["[[Transformers]]"]
supports: ["[[The dataset exponent of a language model is the entropy-decay exponent over twice the correlation-decay exponent]]"]
about: ["[[Predicting scaling exponents from data]]"]
unreported: [initialization]
review: draft
---

Transformers in the style of GPT-2 were trained from scratch on $n$ tokens of [[TinyStories]] or [[WikiText-103]], for many values of $n$. The two exponents of the text were measured apart from these curves, and the exponent predicted by [[The dataset exponent of a language model is the entropy-decay exponent over twice the correlation-decay exponent]] was compared with the measured one.

| Text | $\gamma$ (entropy) | $\beta$ (correlation) | Predicted $\gamma/(2\beta)$ | Measured, first five to eight sizes |
|---|---|---|---|---|
| TinyStories | $0.325 \pm 0.003$ | $0.88 \pm 0.06$ | $0.185 \pm 0.013$ | intervals within $0.173$ to $0.195$ |
| WikiText | $0.265 \pm 0.016$ | $0.94 \pm 0.16$ | $0.141 \pm 0.025$ | intervals within $0.132$ to $0.169$ |

The errors in the first three columns are standard errors, and the intervals in the last hold at the level of 95 per cent. With more sizes in the fit, the measured exponent on TinyStories falls: with 12 sizes its interval is $0.149$ to $0.175$. The loss curves of single context lengths fall on one curve when $n$ is divided by $k^{2\beta}$ and the loss by $k^{-\gamma}$.

```quote
We therefore compute the lower envelope of learning curves across different values of $T$, and estimate the exponent by fitting the first $m$ points of this envelope. Using bootstrap resampling to obtain $95\%$ confidence intervals, we find overlap with the predicted range for up to $10$ of the first $12$ points on TinyStories, and for all $8$ points on WikiText.
```

> [!notation]
> - $\gamma$ — the exponent with which the entropy of the next token falls with the length of the context.
> - $\beta$ — the exponent with which the correlation between two tokens falls with their distance.

## Method

- **Models.** 12 layers, embedding dimension 768 and 98 million parameters; for WikiText also 274 and 600 million. Some runs use rotary position encoding or a LLaMA-style network. The vocabulary has 8192 tokens.
- **Training.** AdamW, with learning rate, weight decay, number of epochs and batch size tuned for each $n$ to the lowest validation loss. The context windows range from 64 to 512 tokens.
- **Exponent of the loss.** A line is fitted on logarithmic axes to the lowest loss over the context windows, for the first sizes $n$. The limit $\mathrm{H}_\infty$ is not subtracted.
- **Correlation exponent.** Counted from the pairs of tokens in the training text.
- **Entropy exponent.** Fitted to the loss at each context length of the model trained on the most data, for the shortest contexts: 1 to 16 tokens on TinyStories, and only the first three points of the curve on WikiText, where the longer contexts have not converged. The entropies cannot be counted directly, because the number of contexts grows exponentially with their length.

> [!notation]
> - $\mathrm{H}_\infty$ — the limit of the entropy of the next token for a long context.

## Remarks

- **One input comes from trained models.** The entropy exponent is read off a trained transformer, so the prediction does not use the text alone. The source finds consistent values with other architectures, among them Mamba and an $n$-gram model.
- **The range is short.** At the largest $n$ the horizon is a few tens of tokens, as the source says in its limitations.
- On TinyStories the LLaMA-style network gives a better collapse of the curves with $\beta$ between $0.6$ and $0.7$ than with the measured $0.88$.
- These exponents are larger than the dataset exponent of about $0.095$ in [[Power-law scaling of the loss with parameters, data and compute]], which was measured on other text with other models. The source does not compute the prediction for that text.
