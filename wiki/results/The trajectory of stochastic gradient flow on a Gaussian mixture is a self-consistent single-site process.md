---
type: result
summary: In the high-dimensional limit the trajectory of stochastic gradient flow on a Gaussian mixture is described by a self-consistent stochastic process for one scalar, the projection of the weights on the noise of a pattern.
rigor: heuristic
provenance: published
source: "[[mignacco2020dynamical]]"
locator: "Section 4, Eqs. (15), (18) and (19)"
models: ["[[Gaussian mixture classification]]"]
assumes: ["[[Gaussian mixture classification task]]", "[[Linear predictor]]", "[[Stochastic gradient flow]]", "[[Logistic loss]]", "[[Ridge penalty on the weights]]", "[[Samples proportional to the input dimension]]", "[[Gaussian initialization of the weights of a single-layer network]]"]
review: draft
---

Consider the [[Gaussian mixture classification task]] classified by a [[Linear predictor|linear predictor]] whose output is $w^\top x/\sqrt{d}$, trained by [[Stochastic gradient flow]] on the [[Logistic loss|logistic loss]] with a [[Ridge penalty on the weights|ridge penalty]] of strength $\lambda$, in the limit [[Samples proportional to the input dimension|in which the samples grow in proportion to the dimension]].

Then the whole trajectory of the algorithm is described by a self-consistent stochastic process for one scalar, the projection $q(t)$ of the weights on the noise of a typical pattern of the data:

- $q(t)$ follows a stochastic differential equation driven by a Gaussian noise, whose drift contains the magnetization of the weights and a response kernel, and whose noise has a covariance kernel;
- the magnetization follows a deterministic differential equation whose driving term is an average over the process, while the squared norm of the weights and the correlation of the weights at two times are averages over the process;
- the response kernel and the covariance of the noise are themselves averages over the same process of the first and second derivatives of the loss, so the process and the kernels have to be solved together;
- once the process is solved, the training loss, the training accuracy and the generalization error are averages over it, and so is the error of a linear classifier on the two-cluster task.

> [!notation]
> - $q(t)$ — the projection of the weights on the noise of a typical pattern of the data at time $t$: the scalar whose process the theory solves for.

```quote
where ${\bf Q}$ and ${\bf m}$ are two dynamical order parameters defined in the supplementary material. Therefore, the dynamics in the $d\rightarrow\infty$ limit satisfies a large deviation principle and we can approximate $Z_{\rm dyn}$ with its value at the saddle point of the action $S$. In particular, one can show that the saddle point equations for the parameters ${\bf Q}$ and ${\bf m}$ can be recast into a self consistent stochastic process for a variable $h(t)$ related to the typical behavior of ${{\bf w}(t)^{\top}{\bf z}_{\mu}}/{\sqrt{d}}$, which evolves according to the stochastic equation:

$$\partial_{t}{h}(t)=-(\lambda+\hat{\lambda}(t))h(t)-\sqrt{\Delta}\,s(t)\,\Lambda^{\prime}\left(y(c),r(t)-Y(t)\right)+\int_{0}^{t}\text{d}t^{\prime}M_{R}(t,t^{\prime})h(t^{\prime})+\xi(t),$$

(15)

where we have denoted by $r(t)=\sqrt{\Delta}h(t)+m(t)(c+\sqrt{\Delta}h_{0})$ and $m(t)$ is the magnetization, namely $m(t)={\bf w}(t)^{\top}{\bf v}^{*}/d$. The details of the computation are provided in the supplementary material.

[...]

The stochastic process for $h(t)$, the evolution of $m(t)$, as well as the statistical properties of the dynamical noise $\xi(t)$ depend on a series of kernels that must be computed self-consistently and are given by

$$\begin{split}\hat{\lambda}(t)&=\alpha\Delta\left<s(t)\Lambda^{\prime\prime}\left(y(c),r(t)\right)\right>,\\
\mu(t)&=\alpha\left<s(t)\left(c+\sqrt{\Delta}h_{0}\right)\Lambda^{\prime}\left(y(c),r(t)\right)\right>,\\
M_{C}(t,t^{\prime})&=\alpha\Delta\left<s(t)s(t^{\prime})\Lambda^{\prime}\left(y(c),r(t)\right)\Lambda^{\prime}\left(y(c),r(t^{\prime})\right)\right>,\\
M_{R}(t,t^{\prime})&=\left.\alpha\Delta\frac{\delta}{\delta Y(t^{\prime})}\langle s(t)\Lambda^{\prime}(y(c),r(t))\rangle\right|_{Y=0}.\end{split}$$

(19)

```

## Derivation

In the source, Section 4 and Appendix A, by a saddle-point argument that is not a proof. The dynamics is written as a dynamical partition function, an integral over the trajectories of the weights of a product of delta functions that enforce the update equation, and that integral is averaged over the training set, the initialization and the process that selects the active examples (Section 4, Eqs. (11) to (14)). The average leaves an integral over two dynamical order parameters with an exponent proportional to the dimension, so the integral is dominated by its saddle point, and the saddle-point equations are recast as the stochastic process for the scalar together with the kernels (Section 4; Appendix A).

## Remarks

- **What the process is.** The scalar is the projection of the weights on the noise of a typical pattern. The magnetization is a second order parameter, which follows a deterministic differential equation driven by an average over the process, and the squared norm of the weights and the two-time correlation of the weights are averages over the process (Section 4). The kernels close the system because they are averages over the same process, which is why the source solves it by iterating between sampling the process and recomputing the kernels (Section 4; Appendix A.3).
- **The role of the batch.** The fraction $\beta$ of active examples and the persistence time $\tau$ of [[Stochastic gradient flow]] enter the process through the statistics of the activity, which is why the theory describes stochastic gradient descent and not only gradient flow (Section 3).
- **What is not assumed.** The derivation places no condition on the initialization beyond its being separable and independent of the data, and the source says the equations can be generalised to another initial distribution (Section 3).
- **The paper's symbols.** The source writes the scalar as `h(t)`, the magnetization as `m(t)`, the noise as `\xi(t)`, its covariance as `M_C` and the response kernel as `M_R`; this note names the scalar $q(t)$ and describes the others, because the letters `h`, `m` and `R` name other quantities elsewhere in the wiki.
- **The loss.** The statement is given here for the [[Logistic loss|logistic loss]], which is the loss of the source's numerical results; the source derives the equations for a generic loss of the margin (Section 2).
