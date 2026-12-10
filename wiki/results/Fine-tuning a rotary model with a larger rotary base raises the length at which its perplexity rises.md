---
type: result
summary: Fine-tuning a rotary-embedding language model with a rotary base larger than 10000, still at its original training length, improves length extrapolation up to an upper bound given by a formula; the source gives no proof of it.
rigor: heuristic
provenance: published
source: "[[liu2023scaling]]"
locator: "Theorem 2"
assumes: ["[[Rotary position encoding with a fixed rotary base]]", "[[Pretrained on a context window of a fixed length]]"]
independent-of: [target, initialization, objective, algorithm, regime]
uses: ["[[Rotary position embedding]]"]
architectures: ["[[Transformers]]"]
about: ["[[Positional encoding]]"]
review: draft
---

Let a language model use the [[Rotary position embedding|rotary position embedding]] and be pretrained on a context window of a fixed length $n_{\text{train}}$, as in [[Pretrained on a context window of a fixed length]] and [[Rotary position encoding with a fixed rotary base]], and let $n_{\text{extra}}$ be its critical dimension: the number of head dimensions whose rotary period $2\pi/\omega_j$ is no longer than $n_{\text{train}}$, so that only those dimensions see a whole period of the sine and cosine during training. If the rotary base is changed to a base $b_{\text{rel}} > 10000$ and the model is fine-tuned still at the context length $n_{\text{train}}$, then the extrapolation performance improves, and the extrapolation upper bound is

$$n_{\text{extra-len}} = 2\pi\, b_{\text{rel}}^{\,n_{\text{extra}} \cdot 2/d_{\text{head}}},$$

with the smallest base that reaches a given bound given in inverse. The source validates the bound against the length at which the perplexity of LLaMA2 7B, 13B and 70B turns, and reports that the tuning points of the perplexity curve match the theoretical upper bounds.

```quote
For RoPE-based LLMs pre-trained with context length $T_{\text{train}}$, if we adjust the base to $\beta>10000$ and conduct fine-tuning still with context length $T_{\text{train}}$, the extrapolation performance of RoPE-based LLMs will get improved. The extrapolation upper bound of RoPE-based LLM with larger bases, $T_{\text{extra}}$, is calculated as follows: [...] $T_{\text{extra}}=2\pi\cdot\beta^{d_{\text{extra}}\cdot\frac{1}{d}}=2\pi\cdot\beta^{\left\lceil{\frac{d}{2}}\log_{10000}{\frac{T_{\text{train}}}{2\pi}}\right\rceil\cdot{\frac{2}{d}}}$.
```

> [!notation]
> - $b_{\text{rel}}$ — the rotary base used at fine-tuning, larger than $10000$. The source writes `\beta`; [[xiong2023effective]] writes the base it raises `b`.
> - $n_{\text{extra}}$ — the critical dimension for extrapolation, the number of head dimensions whose rotary period fits the training length. The source writes `d_{\text{extra}}`.
> - $n_{\text{extra-len}}$ — the context length up to which the formula predicts the model keeps extrapolating. The source writes `T_{\text{extra}}`.
> - $n_{\text{train}}$ — the context length the model was pretrained or fine-tuned at, in tokens.
> - $\omega_j$ — the $j$-th rotary angle, $\omega_j = c^{-2j/d_{\text{head}}}$.
> - $c$ — the rotary base, the constant of the angles, $10000$ in the original form.

## Derivation

Theorem 2 of [[liu2023scaling]], in their Section 3.3, is stated without a proof; the account the source gives with it is this: the first $n_{\text{extra}}$ dimensions of a head have periods that fit the training length, so they start fine-tuning with a strong foundation, while the remaining dimensions are reliable only where the angle $\omega_j(\mathrm{pos}_{\mathrm{q}} - \mathrm{pos}_{\mathrm{k}})$ was observed in training; the updated period of the critical dimension is then an upper bound for the extrapolation, and the formula follows from $n_{\text{extra}}$ and the base.

## Remarks

- The source states the theorem without proving it, and the page records it as a heuristic result for that reason: the support is the comparison of the formula with the perplexity curves (Figure 7) and the three interventions of its Section 3.4, not a derivation.
- The theorem is stated for a base larger than $10000$ and fine-tuning at the original training length; the source's Theorem 1 treats smaller bases, where the extrapolation curve has no obvious breaking point, and its Lemma 1 defines the critical dimension.
- The bound is a formula for the length at which the perplexity is predicted to turn, and the source compares it with the measured turning points of LLaMA2 7B, 13B and 70B (Figure 7), calling the agreement "remarkable alignment" rather than a fit with error bars.
- The account of why the dimensions beyond the critical dimension break extrapolation rests on the periodicity argument of the source's Sections 3.2 and 3.3, illustrated by the attention-score plots of Figures 6 and 8; the three interventions of its Section 3.4 — capping the position indices, Dynamic NTK, and removing the dimensions and fine-tuning — the source offers as compelling evidence for the correlation between the critical dimension, the attention-score shifts and the extrapolation upper bound.
- The result concerns the rotary embedding only; it says nothing about an absolute encoding, and the fine-tuning it assumes is at the original length, so it is not a statement about positional interpolation, which fine-tunes at the extended length.