---
type: result
summary: Transformers and LSTMs pretrained on a synthetic mixture of hidden Markov model concepts learn in-context, and the learning disappears when the latent concept structure is removed or the prompt concept is outside the pretraining family.
rigor: empirical
provenance: published
source: "[[xie2022explanation]]"
locator: "Section 4, Figures 3, 4 and 6, Table 6"
assumes: ["[[GINC dataset]]", "[[The pretraining is by AdamW with a linear learning-rate schedule]]"]
uses: ["[[In-context learning is implicit Bayesian inference over latent concepts]]"]
about: ["[[In-context learning]]"]
unreported: [initialization, objective]
architectures: ["[[Transformers]]", "[[Recurrent networks]]"]
review: draft
---

Pretrain transformers and LSTMs on GINC ([[GINC dataset]]), a synthetic dataset in which each document is generated from one of five hidden Markov model concepts, with about 10 million tokens in total. In-context accuracy improves as the number of examples in the prompt grows and as the length of each example grows, for both architectures. The dataset is built at vocabulary sizes 50, 100 and 150.

Two ablations and an extrapolation test on 4-layer Transformers with vocabulary size 50 show the role of the latent concept structure:

- with pretraining on data from a single concept, in-context learning curves are flat;
- with pretraining on data with random transitions, which contains all possible token transitions, in-context learning also fails;
- with prompts generated from concepts outside the five used in pretraining, in-context learning also fails.

Increasing the depth of the Transformer (4, 12 and 16 layers) steadily improves in-context accuracy; larger Transformers may have the same pretraining loss while the in-context accuracy still improves.

```quote
We train GPT-2-based Transformers (Radford et al., 2019) and LSTMs on three versions of the GINC dataset with vocabulary sizes 50, 100, and 150. [...] Figure 3 shows that for both Transformer and LSTMs, in-context accuracy improves as the number of prompt examples $n$ and the example length $k$ increase, verifying our theory. [...] In Figure 4 (left), we pretrain a 4 layer Transformer on data with only one concept (removing the prior) from $\Theta$, resulting in flat in-context learning curves. Figure 4 (middle) shows that pretraining on random pretraining data, which contains all possible token transitions, in-context learning also fails. [...] When prompts are from random unseen concepts, in-context learning fails to extrapolate. [...] Table 6 shows that even though larger Transformers may have the same pretraining loss (e.g., 12 and 16 layer Transformers both get 1.33 validation loss for vocab size 50), the in-context accuracy still improves (81% to 85% from 12 to 16 layers).
```

## Method

Empirical. [[xie2022explanation]] generate 1000 pretraining documents from a uniform mixture of five HMM concepts and prompts with 0 to 64 examples and example lengths in $\{3, 5, 8, 10\}$, 2500 prompts for each setting. Each result is averaged over 5 pretraining runs; the dataset is described in Appendix F.1 and the models in Appendix F.2 and F.3.

## Remarks

- The target token is chosen as the most likely output under the prompt distribution, so the intrinsic error is zero and the measured error is the model's.
- The dataset is small and synthetic. The source says that its experiments bring up open questions that go beyond its theory, which only studies the pretraining distribution, and that it leaves the effect of model scaling and model architecture open.
