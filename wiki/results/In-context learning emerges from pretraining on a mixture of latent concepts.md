---
type: result
summary: Transformers and LSTMs pretrained on a synthetic mixture of hidden Markov model concepts learn in-context, and the learning disappears when the latent concept structure is removed or the prompt concept is outside the pretraining family.
rigor: empirical
provenance: published
source: "[[xie2022explanation]]"
locator: "Section 4 and Figures 3 and 4"
assumes: ["[[GINC dataset]]", "[[The pretraining is by AdamW with a linear learning-rate schedule]]"]
uses: ["[[In-context learning is implicit Bayesian inference over latent concepts]]"]
about: ["[[In-context learning]]"]
unreported: [initialization, objective]
architectures: ["[[Transformers]]"]
review: draft
---

Pretrain transformers and LSTMs on GINC ([[GINC dataset]]), a synthetic dataset in which each document is generated from one of five hidden Markov model concepts, with about 10 million tokens in total. In-context accuracy improves as the number of examples in the prompt grows and as the length of each example grows, for both architectures. The dataset is built at vocabulary sizes 50, 100 and 150.

Three ablations remove parts of the latent concept structure:

- pretraining on data from a single concept gives flat in-context curves;
- pretraining on data with random transitions, which contains all token transitions but no concepts, gives no in-context learning;
- prompts generated from concepts outside the five used in pretraining also fail.

Increasing the depth of the transformer improves in-context accuracy even when the pretraining loss stays the same.

## Method

Empirical. [[xie2022explanation]] generate 1000 pretraining documents from a uniform mixture of five HMM concepts and prompts with 0 to 64 examples and example lengths in $\{3, 5, 8, 10\}$, 2500 prompts for each setting. Each result is averaged over 5 pretraining runs; the dataset is described in Appendix F.1 and the models in Appendix F.2 and F.3.

## Remarks

- The target token is chosen as the most likely output under the prompt distribution, so the intrinsic error is zero and the measured error is the model's.
- The `architectures` property names only Transformers: the vault has no page for the LSTMs the source also trains, so the finding covers LSTMs as well as transformers and the property cannot say so.
- The dataset is small and synthetic. The source says that its experiments bring up open questions that go beyond its theory, which only studies the pretraining distribution, and that it leaves the effect of model scaling and model architecture open.
