---
type: assumption
summary: Each training example is drawn independently from the data distribution and is visited once, so SGD is driven by fresh noise at every step.
axis: algorithm
source: "[[mei2018mean]]"
locator: "Section 1, One-pass assumption"
review: draft
---

**One-pass SGD** is the setting in which each training example is used at most once: the examples $(x_k,y_k)$ for $k\geq 1$ are independent draws from the data distribution $\mathcal{D}$, training visits them in that order, and no example is revisited. At step $k$ the parameters move by a stochastic gradient step on the loss of the single example $(x_k,y_k)$.

```quote
In practice, the parameters of neural networks are learned by stochastic gradient descent [RM51] (SGD) or its variants. In the present case, this amounts to the iteration

$${\bm{\theta}}_{i}^{k+1}={\bm{\theta}}_{i}^{k}+2s_{k}\,\big(y_{k}-\hat{y}({\bm{x}}_{k};{\bm{\theta}}^{k})\big)\,\nabla_{{\bm{\theta}}_{i}}\sigma_{*}({\bm{x}}_{k};{\bm{\theta}}^{k}_{i})\,$$

(3)

Here ${\bm{\theta}}^{k}=({\bm{\theta}}^{k}_{i})_{i\leq N}$ denotes the parameters after $k$ iterations, $s_{k}$ is a step size, and $({\bm{x}}_{k},y_{k})$ is the $k$-th example. Throughout the paper, we make the following assumption:

One-pass assumption. Training examples are never revisited. Equivalently, $\{({\bm{x}}_{k},y_{k})\}_{k\geq 1}$ are i.i.d. $({\bm{x}}_{k},y_{k})\sim{\mathbb{P}}$.
```

> [!notation]
> - $P$ — the batch size of the online setting of [[rotskoff2022trainability]], Section 4: the number of training examples drawn at every step of learning.

## Remarks

The assumption makes the sequence of examples a source of fresh noise at every step, so that the parameters of the $m$ neurons form an interacting particle system driven by independent noise. The source states that in large-scale applications each example is visited at most a few times, and that there is limited advantage in multiple passes ([[mei2018mean]], Section 1).

Rotskoff and Vanden-Eijnden also analyse an online setting, in which a training data set of batch size $P$ is drawn at every step of learning, from access to infinite data ([[rotskoff2022trainability]], Section 4).