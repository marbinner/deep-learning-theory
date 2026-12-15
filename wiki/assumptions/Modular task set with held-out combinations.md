---
type: assumption
summary: Each task's network is the sum of fixed modules weighted by a sparse task code, and training sees only a subset of the module combinations while evaluation holds others out.
axis: [data, target]
source: "[[kobayashi2024when]]"
locator: "Section 2"
review: draft
---

A **modular task set with held-out combinations** is the setup of [[kobayashi2024when]]: each task is a regression whose network parameters are a sparse combination of $M$ fixed module parameter matrices,

$$A(z) = \sum_{m=1}^{M} z_m \Phi_m, \qquad z \in \mathbb{R}^M,$$

with the modules $\Phi_m$ drawn once and the task code $z$ of each task drawn from a distribution over masks so that every training task uses only the modules its mask allows; the source's sampling draws the nonzero entries from an exponential distribution, so the sampled codes are non-negative. Training sees tasks from a chosen set of masks; the masks held out define the out-of-distribution tasks on which compositional generalization is measured. The number of possible tasks grows exponentially in $M$, so learning every combination independently quickly becomes unfeasible: a held-out combination cannot be learned from demonstration and must be composed from the modules.

```quote
The linear hypernetwork is parameterized by a set of modules $\{\bm{\theta}_{m}\}_{m=1}^{M}$. Given $\bm{z}\in\mathbb{R}^{M}$, it produces task-specific parameters $\bm{W}=\sum_{m=1}^{M}z_{m}\bm{\theta}_{m}$, which are used to parameterize a one hidden layer MLP with GELU nonlinearity and fixed readout weights with a single output unit [...] As a result, each task is obtained through the additive composition of a set of $M$ modules, where each module corresponds to a full set of task network parameters. We can use this structure to explicitly test for compositional generalization by holding out a subset of module combinations during training [...]
```

> [!notation]
> - $z$ — the task code of a task: the vector of weights the task's network parameters are composed from; the source writes it `z`.
> - $\Phi_m$ — the $m$-th module: one fixed set of task-network parameters in the sum; the source writes it `θ_m`.
> - $M$ — the number of modules of the task set; in the source's experiments, $6$.
> - $g$ — the task network: the one-hidden-layer MLP with GELU nonlinearity and fixed readout weights that a task's code parameterizes; the source writes it `g`.
> - $A$ — the parameter matrix of a task's network: the sum the task code times the modules; the source writes it `W`.

## Remarks

- The condition fixes the data and the target together because the task distribution and the target function are one object here: the target of a task is the network $A(z)$ it is given. It says nothing about the model that is trained on the tasks or about how the prompt is formed.
- The source draws the task code of each task from a distribution over masks: nonzero entries sampled from an exponential distribution (hence non-negative), zeroed outside the mask, normalized to sum to one, then the mask added and the outcome rescaled by $0.5$, so that tasks from distinct masks have disjoint support but intersecting span (Appendix C.1, Algorithm 1); the connected and disconnected variants of the training masks are defined in the source by reference to [[schug2024discovering]], whose theory of when compositional generalization is possible the source cites. The code space is $\mathbb{R}^M$ as the source writes it; non-negativity is a property of the sampled distribution, not of the space.
- The condition names the task set, not the architecture: a statement that assumes it may be about any model trained on such tasks, and the statements of [[kobayashi2024when]] assume it for transformers reading the tasks in context.
- The source writes the latent code `z` and the modules `θ_m`; because $θ$ is reserved on this wiki for the trainable parameters, this note writes the modules $\Phi_m$ and declares them, and quotes the source's spelling inside the quote block as the source wrote it. The label of an input $x$ is the value $g(x, A(z))$ that the task's network computes.