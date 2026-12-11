---
type: result
summary: Across the pretrained models it evaluates, up to 20B parameters, the tuned lens gives lower-perplexity and less biased predictions than the logit lens at every layer, whether or not the last transformer layer is kept.
rigor: empirical
provenance: published
source: "[[belrose2023tuned]]"
locator: "Section 3, Figures 3, 4 and 5"
assumes: ["[[Causal language modeling on natural text]]", "[[Next-token prediction on text]]", "[[Held-out natural text]]"]
unreported: [initialization, algorithm]
architectures: ["[[Transformers]]"]
uses: ["[[Prediction trajectory]]"]
about: ["[[Logit lens and tuned lens]]"]
review: draft
---

On the autoregressive language models the paper evaluates — the GPT-2, GPT-Neo, OPT, BLOOM and Pythia families and GPT-NeoX-20B — the [[Tuned lens]] gives predictions of lower perplexity than the [[Logit lens|logit lens]] at every layer, and lower variance across independently trained models of one family. This holds whether the last transformer layer is kept in the probe or left out of it, so that the improvement is not a consequence of reading the last layer. The bias of the tuned lens relative to the final-layer distribution is also lower, at every layer of GPT-Neo-2.7B.

```quote
We find that the tuned lens resolves the problems with the logit lens discussed in Section 2: it has significantly lower bias (Figure 3), and much lower perplexity than the logit lens across the board (Figure 5, Appendix A).
```

## Method

For each model, a translator is fitted at every layer of the frozen model on a slice of held-out text, by gradient descent on the KL divergence between the lens's distribution and the model's final-layer distribution, and evaluated on another slice. Perplexity is computed from the distribution that each lens assigns to the tokens that actually follow, at each layer, and the bias is the Kullback–Leibler divergence between the average distribution of the lens and that of the final layer. The same comparison is made with the last transformer layer left out of the probe, and across the checkpoints of a model family, so that the spread across seeds and sizes is visible.

## Remarks

- The comparison is between two lenses on the same held-out text and the same models; it does not say that either lens recovers the computation of the model, which the causal measurements of the source address separately.
- The tuned lens is not free: one translator per layer is trained, whereas the logit lens uses the model's read-out unchanged. The source reports that the training is fast and publishes fitted lenses.
- The later version of the paper reports that the tuned lenses trained in earlier versions were undertrained, because the optimizer used then was slow; lenses trained with the Muon optimizer reach lower KL divergence, and the source did not repeat every experiment with them.
