---
type: result
summary: 'The attention heads of pre-trained BERT models, read as the update rule of a modern Hopfield network, operate predominantly in metastable states: very large averaging in the lower layers, large and small in the middle, medium in the last.'
rigor: empirical
provenance: published
source: "[[ramsauer2020hopfield]]"
locator: "Section 4 and Appendix A.5.1"
unreported: [data, target, initialization, objective, regime]
models: ["[[Hopfield network]]"]
architectures: ["[[Transformers]]"]
review: draft
---

The attention of a pre-trained transformer head is the update rule of a modern Hopfield network ([[The update rule of a modern Hopfield network is the attention mechanism of the transformer]]), so each head's softmax weights are the softmax vector $q$ of that network and the size of a head's metastable state is measured by the minimal number $r$ of softmax values that sum up to $0.90$. Reading the heads of pre-trained [[BERT]] models this way, [[ramsauer2020hopfield]] find that the heads are predominantly in metastable states, in four classes by the median $\bar{r}$ of the distribution of $r$ across sequences: class (I), averaging over a very large number of patterns, when $\bar{r} > \frac{1}{2}N$; class (II), large, when $\frac{1}{8}N < \bar{r} \le \frac{1}{2}N$; class (III), medium, when $\frac{1}{32}N < \bar{r} \le \frac{1}{8}N$; and class (IV), small, when $\bar{r} \le \frac{1}{32}N$. Operating classes (I) are abundant in the lower layers, classes (II) and (IV) in the middle layers, and class (III) in the last layers.

```quote
We observed that the attention heads of transformer and BERT models are predominantly in metastable states, which are categorized into four classes: (I) averaging over a very large number of patterns (very large metastable state or fixed point (a)), (II) averaging over a large number of patterns (large metastable state), (III) averaging over a medium number of patterns (medium metastable state), (IV) averaging over a small number of patterns (small metastable state or fixed point (c)). For analyzing the metastable states, we calculated the minimal number $k$ of $\mathrm{softmax}$ values required to sum up to $0.90$. Hence, $k$ indicates the size of a metastable state. [...] Concretely, for $N$ tokens and for $\bar{k}$ as the median of the distribution, a head is classified as operating in class (I) if $1/2N<\bar{k}$, as operating in class (II) if $1/8N<\bar{k}\leqslant 1/2N$, as operating in class (III) if $1/32N<\bar{k}\leqslant 1/8N$, and as operating in class (IV) if $\bar{k}\leqslant 1/32N$. [...] Operating classes (II) (large metastable states) and (IV) (small metastable states) are often observed in the middle layers. Operating class (I) (averaging over a very large number of patterns) is abundant in lower layers. [...] Operating class (III) (medium metastable states) is predominant in the last layers.
```

> [!notation]
> - $N$ — the number of tokens of a sequence, the number of stored patterns of the modern Hopfield network that the head's update averages over.
> - $q$ — the softmax vector of a modern Hopfield network: the weights the update places on the stored patterns. The source writes `p`.
> - $r$ — the minimal number of softmax values that sum to $0.90$: the size of a head's metastable state. The source writes `k`.

## Method

The analysis is in [[ramsauer2020hopfield]], Section 4 and Appendix A.5.1. The pre-trained models from Hugging Face are passed through their transformer layers, the softmax weights of each head are computed, and for each head and each sequence the minimal number $r$ of softmax values that sum to $0.90$ is counted; the distribution of $r$ across sequences is then classified by its median $\bar{r}$ against the token count $N$ as above.

## Remarks

- The finding is empirical, on pre-trained BERT-style models of the size the source analyses; the classes are a reading of the heads through the equivalence of the update rule with attention, and the source itself reports similar observations in other studies (Toneva & Wehbe, 2019; Tay et al., 2020).
- The three kinds of fixed point of the modern Hopfield network that the heads are classified against are the global fixed point averaging over all patterns, the metastable states averaging over a subset of patterns, and the fixed points that store a single pattern ([[ramsauer2020hopfield]], Section 2 and Appendix A.1.5).
- The reading says what the heads compute at inference, not how they were trained; the source also tracks how the classes develop during training ([[ramsauer2020hopfield]], Appendix A.5.1.3–4) but does not claim the Hopfield view explains how training drives the heads.