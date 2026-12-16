---
type: assumption
summary: Each pretraining task is a class-conditional Gaussian mixture classification task with a random class mean, balanced labels and Gaussian noise.
axis: [data, target]
source: "[[frei2024trained]]"
locator: "Assumption 3.1"
review: draft
---

Each task is a class-conditional Gaussian mixture classification task over $k+1$ examples. For each task, the class mean $\mu$ is drawn uniformly from the sphere of radius $r$ in $\mathbb{R}^d$, the clean label $y$ is uniform on $\{-1,1\}$, the noise vector $z\sim\mathcal{N}(0,\Lambda)$ has positive-definite covariance $\Lambda$, and the input is

$$x = y\mu + z.$$

The mean is drawn once per task, while the label and the noise vector are drawn independently for each example; the tasks are independent of one another.

```quote
In the linear regression setting, there is a natural distribution of pre-training tasks that serves as a basis for a number of theoretical works on in-context learning in that setting [Osw+22, Aky+22, ZFB24, Ahn+23], namely, a fixed distribution over the features $x$ and a Gaussian prior over the weights $w_{\tau}$ for each task $\tau$ and labels generated as $y=w_{\tau}^{\top}x$ per task. We are unaware of any prior works in the linear classification setting, so we propose the following. We assume each task is a random instance of a class-conditional Gaussian mixture model with cluster means $\mu_{\tau}\sim\mathsf{Unif}(R\cdot\mathbb{S}^{d-1})$. In particular, we assume the following.

#### Assumption 3.1 .

Let $\Lambda\succ 0$ be a symmetric positive-definite $d\times d$ matrix and let $B,N\geq 1$ and $R>0$. Let $\tau=1,\dots B$ and $i=1,\dots,{N+1}$.

- 1.

Let $\mu_{\tau}\stackrel{{\scriptstyle\mathrm{i.i.d.}}}{\sim}\mathsf{Unif}(R\cdot\mathbb{S}^{d-1})$ be uniform on the sphere of radius $R$ in $d$ dimensions.

- 2.

Let $z_{\tau,i}\stackrel{{\scriptstyle\mathrm{i.i.d.}}}{\sim}\mathsf{N}(0,\Lambda)$, and $y_{\tau,i}\stackrel{{\scriptstyle\mathrm{i.i.d.}}}{\sim}\mathsf{Unif}(\{\pm 1\})$, where $\mu_{\tau}$, $z_{\tau,i}$ and $y_{\tau,i}$ are mutually independent.

- 3.

Set $x_{\tau,i}:=y_{\tau,i}\mu_{\tau}+z_{\tau,i}$.
```

> [!notation]
> - $T$ — the number of pretraining tasks; the source writes it `B`, which this wiki reserves for the batch size.
> - $\mu$ — the class-mean vector of a task; the source writes it `mu_tau`.
> - $r$ — the radius of the sphere on which the class mean is drawn; the source writes it `R`, which this wiki reserves for the risk.
> - $z$ — the Gaussian noise vector of an example.
> - $\Lambda$ — the positive-definite covariance matrix of $z$.

## Remarks

- The source writes the number of pretraining tasks as `B`, the number of examples per task as `N`, the sphere radius as `R`; this note writes them $T$, $k$ and $r$ where needed, with $k$ the global count of labelled examples in a pretraining task before the query.
- The labels are balanced and the class mean is random per task, so every task has its own signal direction.
