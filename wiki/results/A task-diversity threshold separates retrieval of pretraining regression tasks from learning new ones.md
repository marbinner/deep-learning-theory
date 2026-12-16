---
type: result
summary: A transformer pretrained on a finite set of noisy linear regression tasks matches the Bayes estimator for those tasks at low task diversity and approaches ridge regression on new tasks above a diversity threshold.
rigor: empirical
provenance: published
source: "[[raventos2023pretraining]]"
locator: "Sections 3.1 and 3.2, Figures 2, 3 and 6, and Appendix E"
about: ["[[Learning a task or recognizing one]]", "[[In-context learning]]"]
shows: ["[[Task learning]]"]
assumes: ["[[Finite uniform set of linear regression pretraining tasks]]", "[[Next-token prediction mean squared error on task sequences]]", "[[Trained by Adam with a one-cycle learning rate schedule]]"]
unreported: [initialization]
models: ["[[Linear regression]]"]
architectures: ["[[Transformers]]"]
review: draft
---

Pretrain a decoder-only transformer of GPT-2 architecture, with 8 layers, 128-dimensional embeddings and 2 heads (the base model), on sequences of noisy linear regression examples from [[Finite uniform set of linear regression pretraining tasks]], with $d = 8$, $k = 16$ and $\sigma^2 = 0.25$. At low task diversity — $M$ up to about $2^6$ tasks in the base model — the transformer's mean squared error on tasks from $\mathcal{T}_{\text{pretrain}}$ closely tracks the discrete minimum-mean-squared-error estimator optimal for the finite pretraining distribution, while it significantly underperforms ridge regression on new tasks drawn from $\mathcal{T}_{\text{true}}$. At higher task diversity, above about $2^6$ tasks, its predictions depart from the discrete estimator and approach ridge regression under both distributions, and it significantly outperforms the discrete estimator on new tasks at the cost of not fully minimizing its pretraining loss. When the number of sequences per task grows, the crossover sharpens into a task-diversity threshold between $2^{14}$ and $2^{15}$ tasks in the base model, and lies between $2^{11}$ and $2^{12}$ for the small model. The paper reads the low-diversity regime as Bayesian estimation with the pretraining task prior and the high-diversity regime as non-Bayesian learning of new tasks, and reports that the threshold increases with task dimension over $d \in \{8, 16, 32\}$.

```quote
Low task diversity phase: the PT is Bayesian with respect to the pretraining distribution and cannot solve new tasks.
At low pretraining task diversity—$M$ up to about $2^{6}$—the PT’s MSE closely tracks that of dMMSE on tasks sampled from $\mathcal{T}_{\text{Pretrain}}$ (Fig. 2 top left); the PT performs optimally on tasks seen during pretraining.
But it significantly underperforms on new tasks sampled from $\mathcal{T}_{\text{True}}$, indicated by the gap in MSE between the PT and Ridge (Fig. 2, bottom left). In this regime, it behaves like the Bayesian estimator with prior $\mathcal{T}_{\text{Pretrain}}$.

High task diversity phase: the PT is non-Bayesian with respect to the pretraining task distribution and can solve new tasks. At higher task diversities—above $2^{6}$ pretraining tasks—the PT’s MSE deviates from dMMSE and approaches Ridge under both $\mathcal{T}_{\text{Pretrain}}$ and $\mathcal{T}_{\text{True}}$. Crucially, the PT starts to significantly outperform dMMSE on unseen tasks sampled from $\mathcal{T}_{\text{True}}$ (Fig. 2 bottom left) at the expense of not fully minimizing its training objective, $L^{\mathcal{T}_{\text{Pretrain}}}$ (gap between PT and dMMSE under $\mathcal{T}_{\text{Pretrain}}$, Fig. 2 top left). This suggests that, a PT trained on a finite but large number of pretraining tasks can learn fundamentally new tasks in-context and this ability depends on it deviating from the optimal Bayesian estimator on the pretraining task distribution.
```

## Method

Empirical. [[raventos2023pretraining]] train decoder-only transformers with GPT-2 architecture, either the base model with 8 layers, 128-dimensional embeddings and 2 heads or a small model with 4 layers, 64-dimensional embeddings and 2 heads, with Adam and a one-cycle triangle learning rate schedule with 50% warmup (Section 3). The base model is trained with batch size 256 for 500K steps; batch size is varied from 256 to 512 to 1024 at fixed steps, or steps from 500K to 1M at fixed batch size, to increase the number of sequences per task (Section 3.1 and Appendix B). Performance is compared with the discrete minimum-mean-squared-error estimator and ridge regression with ridge parameter $\sigma^2$, using the normalized mean squared error on tasks drawn from $\mathcal{T}_{\text{pretrain}}$ and $\mathcal{T}_{\text{true}}$ and the prediction distance of Eq. (4) (Section 2).

## Remarks

- The low-diversity behavior is retrieval of a task from the finite pretraining set, not learning a new regression function; the high-diversity behavior approaches the ridge estimator that is optimal on the Gaussian task distribution $\mathcal{T}_{\text{true}}$. The paper thereby identifies the pretraining task diversity as one change that separates selecting a familiar task from learning a new one in this setting.
- The paper also reports that weight decay lowers the threshold, increasing depth or embedding size raises it for the small model (Section 3.3), and that the threshold holds when sequences per task increase through training steps as well as batch size (Figure 3).
- The analysis is for linear regression with isotropic Gaussian inputs and Gaussian label noise; the paper leaves how the matter carries over to natural language and notes that measuring task diversity in natural corpora is unclear (Section 5).
