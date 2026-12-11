---
type: definition
kind: procedure
aliases: [Local SGD, Parallel SGD]
summary: Parallel workers that each take stochastic gradient steps on their own copy of the parameters and replace the copies by their average every so many steps.
axis: algorithm
source: "[[stich2019local]]"
locator: "Section 2, Eq. (4) and Definition 2.1"
review: draft
---

**Local SGD** runs $J$ workers in parallel from a common initialization $\theta_0$. At step $t$ worker $k$ takes a step of [[Stochastic gradient descent (definition)|stochastic gradient descent]] on its own copy of the parameters, at the learning rate $\eta_t$. At the steps in a synchronization set $\mathcal{I} \subseteq \{1, \dots, T\}$ the copies are replaced by their average, so that

$$
\theta^k_{t+1} =
\begin{cases}
\theta^k_t - \eta_t \, g^k_t, & t+1 \notin \mathcal{I}, \\[2pt]
\frac{1}{J} \sum_{j=1}^{J} \bigl( \theta^j_t - \eta_t \, g^j_t \bigr), & t+1 \in \mathcal{I},
\end{cases}
$$

where $g^k_t$ is the stochastic gradient that worker $k$ computes at step $t$. The **gap** $h$ of the run is the largest number of steps between two consecutive synchronizations, so that a run with $h=1$ is minibatch SGD of batch size $J$ and a run that synchronizes once is one-shot averaging.

```quote
The algorithm local SGD (depicted in Algorithm 1) generates in parallel $K$ sequences $\{\mathbf{x}_{t}^{k}\}_{t=0}^{T}$ of iterates, $k\in[K]$. Here $K$ denotes the level of parallelization, i.e. the number of distinct parallel sequences and $T$ the number of steps (i.e. the total number of stochastic gradient evaluations is $TK$). Let $\mathcal{I}_{T}\subseteq[T]$ with $T\in\mathcal{I}_{T}$ denote a set of synchronization indices. Then local SGD evolves the sequences $\{\mathbf{x}_{t}^{k}\}_{t=0}^{T}$ in the following way:

$\displaystyle\mathbf{x}_{t+1}^{k}:=\begin{cases}\mathbf{x}_{t}^{k}-\eta_{t}\nabla f_{i_{t}^{k}}(\mathbf{x}_{t}^{k})\,,&\text{if }t+1\notin\mathcal{I}_{T}\\
\frac{1}{K}\sum_{k=1}^{K}\bigl(\mathbf{x}_{t}^{k}-\eta_{t}\nabla f_{i_{t}^{k}}(\mathbf{x}_{t}^{k})\bigr)&\text{if }t+1\in\mathcal{I}_{T}\end{cases}$

(4)

where indices $i_{t}^{k}\sim_{\rm u.a.r.}[n]$ and $\{\eta_{t}\}_{t\geq 0}$ denotes a sequence of stepsizes. If $\mathcal{I}_{T}=[T]$ then the synchronization of the sequences is performed every iteration. In this case, (4) amounts to parallel or mini-batch SGD with mini-batch size $K$. [...] For the ease of presentation, we assume here that each worker in local SGD only processes a mini-batch of size $b=1$. This can be done without loss of generality, as we discuss later in Remark 2.4.
```

> [!notation]
> - $J$ — the number of workers.
> - $T$ — the number of steps of the run, counted per worker.
> - $\mathcal{I}$ — the synchronization set: the steps at which the workers' copies are averaged.
> - $h$ — the gap: the largest number of steps between two consecutive synchronizations.

## Remarks

- The source writes the parameters of worker $k$ as `\mathbf{x}^k_t` and the example that the worker samples as `i^k_t`; the wiki writes $\theta^k_t$ and keeps the step itself as a stochastic gradient $g^k_t$.
- The source varies the minibatch size per worker in Remark 2.4: a run at minibatch size $B$ per worker has the variance of an average over $B$ examples in place of the variance of one example.
- The definition says nothing about how the workers' data relate to each other. Whether they all sample from one training set, or each has its own objective, is a condition on the data, and the results that need one of the two say which they mean.
