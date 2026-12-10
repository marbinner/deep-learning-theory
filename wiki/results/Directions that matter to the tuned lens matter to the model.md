---
type: result
summary: At layer 18 of Pythia 410M, the directions whose erasure moves the tuned lens most also move the model's output, with a Spearman correlation of 0.89 between the two influences and no direction that is influential only on the lens.
rigor: empirical
provenance: published
source: "[[belrose2023tuned]]"
locator: "Section 4.1 and Figure 8"
assumes: ["[[Causal language modeling on natural text]]", "[[Next-token prediction on text]]", "[[Held-out natural text]]"]
unreported: [initialization, algorithm]
architectures: ["[[Transformers]]"]
about: ["[[Logit lens and tuned lens]]"]
review: draft
---

The source finds the directions in the hidden state at layer $l$ whose erasure moves the [[Tuned lens]] the most, and then erases the same directions in the model's own hidden states. The influence of a unit direction is the expected Kullback–Leibler divergence between the output of a function of the hidden state before and after the component along that direction is replaced by its mean over the data, a mean ablation. The directions are found one at a time, each of maximum influence among those orthogonal to the ones already found, which the paper calls causal basis extraction. At layer 18 of Pythia 410M, the influence of a direction on the tuned lens and its influence on the model's output have a Spearman correlation of 0.89, and no direction is influential on the tuned lens while being uninfluential on the model.

```quote
We report the resulting causal influences for Pythia 410M, $\ell=18$ in Figure 8; results for all layers can be found in Figure 20 in the Appendix. In accordance with Property 1, there is a strong correlation between the causal influence of a feature on the tuned lens and its influence on the model (Spearman $\rho=0.89$). Importantly, we don't observe any features in the lower right corner of the plot (features that are influential in the tuned lens but not in the model).
```

## Method

A hidden state is taken from layer 18 of Pythia 410M on a batch of 131,072 tokens sampled from the Pile validation set. For a unit direction, the mean-ablation map replaces its component by the mean of that component over the batch, and the influence is the expected KL divergence between the lens's output before and after, optimised over directions by L-BFGS from the singular vectors of the lens. Each direction found is then erased in the model's hidden states, and the influence on the model is the expected KL divergence between the model's output on the input and the output of the remaining layers applied to the ablated state. The two influences are compared over the directions of the basis, and their rank correlation is reported; the same measurement is made at every layer of the model.

## Remarks

- The result is about the directions that matter to one lens at one layer of one model, and the paper reports the same comparison at every layer in its Figure 20; the number quoted here is the one in the text, layer 18 of Pythia 410M.
- The model is somewhat more sensitive than the lens: even the least influential directions of the lens move the model's output, which is the shape of the plot the source describes.
- The correlation says that the lens and the model agree on which directions matter, not that the lens's distribution is the model's or that the lens recovers the computation between them.
