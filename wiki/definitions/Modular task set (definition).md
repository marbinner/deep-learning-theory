---
type: definition
kind: object
summary: A set of regression tasks whose network parameters are sparse combinations of shared modules, with some module combinations held out of training; the setting that measures in-context compositional generalization.
axis: [data, target]
source: "[[kobayashi2024when]]"
locator: "Section 2, Appendix C.1"
review: draft
---

The **modular task set** of [[kobayashi2024when]] is a set of regression tasks built from a shared linear hypernetwork. Each task has a task code $z \in \mathbb{R}^M$ that selects which modules enter its network and with what weights; the network is a one-hidden-layer MLP with GELU nonlinearity, whose hidden-layer weights are $A(z) = \sum_{m=1}^{M} z_m \Phi_m$ for fixed module matrices $\Phi_m$, with fixed readout weights and a single output unit. The labels are noiseless, with the label of input $x$ the value $g(x, A(z))$ that the task's network computes, and the inputs are drawn from a uniform distribution on a box. The source's sampling adds two normalizations this definition does not restate: the generated weight $A(z)$ is normalized by its operator norm so that the forward pass is well-behaved (Appendix C.1), and the sampled task code, after the mask is added to it, is rescaled by $0.5$ so that tasks from distinct masks have disjoint support but intersecting span (Appendix C.1). The training tasks are drawn from a set of masks over the $M$ modules; the combinations of modules outside those masks are the held-out tasks on which out-of-distribution performance is measured. In the source's experiments $M = 6$, the input dimension is $16$, the hidden dimension is $16$ and the output is one-dimensional.

```quote
Specifically, we will leverage a task-shared linear hypernetwork (Ha et al., 2017) that defines a regression task given a low-dimensional task code $\bm{z}$ as shown in Figure 1A. The linear hypernetwork is parameterized by a set of modules $\{\bm{\theta}_{m}\}_{m=1}^{M}$. Given $\bm{z}\in\mathbb{R}^{M}$, it produces task-specific parameters $\bm{W}=\sum_{m=1}^{M}z_{m}\bm{\theta}_{m}$, which are used to parameterize a one hidden layer MLP with GELU nonlinearity and fixed readout weights with a single output unit, $g:(\bm{x},\bm{W})\mapsto g(\bm{x},\bm{W})$. [...] For all experiments, we fix the task latent variable dimension to $M=6$, input dimension to $d=16$, hidden dimension of the teacher to $h=16$, and output dimension to $o=1$.
```

> [!notation]
> - $z$ — the task code of a task: the vector of weights that the task's network parameters are composed from; the source writes it `z`.
> - $\Phi_m$ — the $m$-th module: one fixed matrix of task-network parameters in the hypernetwork's sum; the source writes it `θ_m`.
> - $g$ — the task network: the one-hidden-layer MLP with GELU nonlinearity and fixed readout weights that a task's code parameterizes; the source writes it `g`.
> - $A$ — the parameter matrix of a task's network: the sum the task code times the modules; the source writes it `W`.
> - $M$ — the number of modules of the task set; in the source's experiments, $6$.

## Remarks

- The definition is the data-generating process of the source, quoted from Section 2 and Appendix C.1; it gives the shape of the task and the sizes, not the source's two normalizations — of the generated weight by its operator norm, and of the task code by $0.5$ after the mask is added (Appendix C.1) — which the text above records; the masks over modules that select the training tasks and the held-out ones are listed in the source's Table 1.
- The out-of-distribution score of the source is an $R^2$: the mean squared error of the prediction on held-out tasks normalized by the mean squared error of predicting the mean of the shown labels, averaged over 16 000 held-out sequences (Appendix C.2).
- The condition of [[Modular task set with held-out combinations]] is the abstract shape of this definition — modules, a sparse task code and held-out combinations — without the MLP, the noiseless labels or the sizes.
- The source names its modules `θ_m` and its parameter matrix `W`; because $θ$ and $W$ are reserved on this wiki, this note writes the modules $\Phi_m$ and the parameter matrix $A$, and declares them, and quotes the source's spelling inside the quote block as the source wrote it.
- In the source's notation the label is a regression $y = g(x, W)$; this wiki keeps $y$ for a label of the data distribution and writes the label of $x$ as $g(x, A(z))$, because no note in this wiki's reach gives $g$ another meaning.