---
type: assumption
summary: Pretraining sequences of noisy linear regression examples whose latent vector is drawn uniformly from a finite set of tasks, evaluated on tasks from that set and on new tasks drawn from a Gaussian.
axis: [data, target]
source: "[[raventos2023pretraining]]"
locator: "Sections 2 and 3"
models: ["[[Linear regression]]"]
review: draft
---

Each task is a latent vector $w \in \mathbb{R}^d$. A sequence of $k$ examples for one task consists of inputs $x_1, \dots, x_k$ drawn independently from $\mathcal{N}(0, I_d)$, with scalar targets $y_i = w^\top x_i + \varepsilon_i$, where the noise terms $\varepsilon_i$ are drawn independently from $\mathcal{N}(0, \sigma^2)$. During pretraining the latent vector is drawn from a distribution $\mathcal{T}_{\text{pretrain}}$ that is uniform over a finite set of $M$ tasks $w^{(1)}, \dots, w^{(M)}$, each drawn independently from $\mathcal{N}(0, I_d)$; the number $M$ is the task diversity. Evaluation is on tasks seen during pretraining drawn anew from $\mathcal{T}_{\text{pretrain}}$, and on new tasks drawn from $\mathcal{T}_{\text{true}} = \mathcal{N}(0, I_d)$. The main experiments use $d = 8$, $k = 16$ and $\sigma^2 = 0.25$.

```quote
Each ICL task corresponds to a latent $D$-dimensional regression vector, $\mathbf{w}\in\mathbb{R}^{D}$.
At inference time, the transformer takes as input a sequence of $K$ data-target pairs, $(\mathbf{x}_{1},y_{1},...,\mathbf{x}_{K},y_{K})$, which are the in-context examples corresponding to this single task $\mathbf{w}$.
For $k\in\{1,...,K\}$, the data are drawn i.i.d. from a $D$-dimensional standard normal distribution, $\mathbf{x}_{k}\sim\mathcal{N}(\mathbf{0},\mathbf{I}_{D})$, and the targets are scalars given by $y_{k}=\mathbf{w}^{\intercal}\mathbf{x}_{k}+\varepsilon_{k}$.
The $\varepsilon_{k}$’s are noise scalars drawn i.i.d. from a normal distribution with mean 0 and variance $\sigma^{2}$, $\varepsilon_{k}\sim\mathcal{N}(0,\sigma^{2})$.
[...]
The latent regression vector for each sequence is drawn from the pretraining task distribution, $\mathcal{T}_{\text{Pretrain}}$.
This distribution has limited diversity as it is the uniform distribution over a finite set of $M$ tasks, $\mathcal{T}_{\text{Pretrain}}=\mathcal{U}\{\mathbf{w}^{(1)},...,\mathbf{w}^{(M)}\}$.
Each task in $\mathcal{T}_{\text{Pretrain}}$ is drawn i.i.d from a $D$-dimensional standard normal distribution, $\mathbf{w}^{(i)}\sim\mathcal{N}(\mathbf{0},\mathbf{I}_{D}),\ i\in{1,...,M}$.
By increasing the number of tasks, $M$, in $\mathcal{T}_{\text{Pretrain}}$, we can increase the diversity of the pretraining data.
```

> [!notation]
> - $M$ — the number of tasks in the finite pretraining task set.
> - $\varepsilon_i$ — the additive label noise on demonstration $i$.
> - $\mathcal{T}_{\text{pretrain}}$ — the uniform distribution over the $M$ pretraining tasks.
> - $\mathcal{T}_{\text{true}}$ — the isotropic Gaussian distribution over all regression vectors.

## Remarks

- The source writes the dimension as `D`, the number of demonstrations as `K`, and the two task distributions as `\mathcal{T}_{\text{Pretrain}}` and `\mathcal{T}_{\text{True}}`; this note writes $d$, $k$, $\mathcal{T}_{\text{pretrain}}$ and $\mathcal{T}_{\text{true}}$.
- The statement that assumes this condition compares the trained transformer with two optimal estimators: the discrete minimum-mean-squared-error estimator for $\mathcal{T}_{\text{pretrain}}$ and ridge regression with ridge parameter $\sigma^2$ for $\mathcal{T}_{\text{true}}$.
