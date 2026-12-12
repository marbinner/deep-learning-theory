---
type: result
summary: The average top-1 error of overtrained language models on downstream tasks follows a power law in the perplexity, and chained with the loss law it predicts the average downstream error of a 6.9B model to within 0.05 per cent relative error.
rigor: empirical
provenance: published
source: "[[gadre2024language]]"
locator: "Section 2.3, Eqs. (5) and (6), and Section 4, Table 2"
assumes: ["[[Next-token prediction on text]]", "[[Cross-entropy of the next token]]", "[[Adam with a cosine learning rate schedule and warm-up]]", "[[C4]]", "[[RedPajama]]"]
uses: ["[[Token multiplier]]", "[[Power-law scaling of the test loss]]"]
architectures: ["[[Transformers]]"]
unreported: [initialization]
about: ["[[Overtraining small models]]"]
review: draft
---

For the transformer language models of the source's testbed, the average top-1 error over downstream tasks falls as the loss falls, following an exponential in the loss or, equivalently, a power law in the perplexity,

$$\mathrm{Err} = \varepsilon - k_{\mathrm{err}} \, \mathrm{PP}^{-\gamma_{\mathrm{err}}},$$

where $\mathrm{PP} = \exp(R)$ is the perplexity and $\varepsilon$, $k_{\mathrm{err}}$ and $\gamma_{\mathrm{err}}$ are fitted. Chaining this law with the loss law of [[Overtraining leaves the exponent of the compute scaling unchanged]] predicts, using 20 times less compute, the average top-1 error of a 6.9-billion-parameter model trained on 138 billion RedPajama tokens to within 0.05 per cent relative error, and of the 1.4-billion, 900-billion-token model to within 3.6 per cent; the loss side of the chain is evaluated on the C4 evaluation set and the error side on the 17-task average, and the source gives the average error for each of the three training distributions separately (0.05 per cent on RedPajama, 0.14 per cent on C4, 2.94 per cent on RefinedWeb, Table 2). Predictions of individual tasks are much noisier than predictions of the average.

> [!notation]
> - $\mathrm{Err}$ — the average top-1 error over the downstream tasks of the evaluation split.
> - $\mathrm{PP}$ — the perplexity of the model on the evaluation set, $\exp$ of its loss.
> - $\varepsilon$, $k_{\mathrm{err}}$, $\gamma_{\mathrm{err}}$ — the fitted constants of the downstream law: the error it approaches as the perplexity grows, the prefactor, and the exponent; the source writes them `\epsilon`, `k` and `\gamma`.

```quote
Based on the exponential decay we observe in Figure 3, we propose the following relationship between downstream average top-1 error Err and loss $L$, [...] Namely, Err follows a power law in PP that is bounded from above by $\epsilon$ signifying arbitrarily high error and from below by $\epsilon-k\cdot\exp(-\gamma E)$, where $E$ is the Bayes error from Equation (4).
```

## Method

The source fits the exponential-decay form to pairs of loss and average top-1 error over the 17-task split of Section 3.4, a subset of the benchmark chosen so that at least one small model beats chance by 10 points on it (Section 3.4); the fit takes about 1,000 A100 hours (Table 1). It then chains the fit with the loss law of Equation (4) to predict the average error as a function of compute and multiplier (Section 2.3). The quoted errors are for the 6.9B and 1.4B runs of the testbed on RedPajama (Section 4, Table 2).

## Remarks

- The source notes that removing the 1.4B model from the fit of the downstream law makes the prediction error jump from 0.05 per cent to 10.64 per cent on the 17-task split for the 6.9B prediction, so downstream prediction needs more compute invested in its fit than loss prediction does (Section 4).
- The law is fitted and validated on the average over the 17-task split; the source says that individual task predictions are significantly more noisy and leaves them to future work (Sections 3.4 and 4, Appendix F).
- The source observes that multipliers other than 20 — such as 10, 40 and 80 — all lie near the compute-optimal frontier of its runs, while $M = 5$ scales unreliably (Section 4, Figure 9), and that Chinchilla 70B was trained at $M = 20$ and LLaMA-2 7B at $M \approx 290$ (Section 5).
- The source does not consider post-training: whether overtraining the base model pays off after fine-tuning is left open (Section 6).
- The source writes the error as `\textsf{Err}`, the loss as `L` and its constants as `\epsilon`, `k` and `\gamma`; this note writes them $\mathrm{Err}$, $R$ and $\varepsilon$, $k_{\mathrm{err}}$ and $\gamma_{\mathrm{err}}$, because $k$ and `\gamma` have other meanings in the wiki.