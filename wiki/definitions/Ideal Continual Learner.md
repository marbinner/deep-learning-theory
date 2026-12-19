---
type: definition
kind: procedure
summary: The ideal continual learner solves each task by minimizing its empirical loss over the minimizers of all previous tasks, so it never forgets when the tasks share a global minimizer.
axis: objective
source: "[[peng2023ideal]]"
locator: "Definition 1, Eq. (2)"
review: draft
---

The **ideal continual learner** is the algorithm that faces the tasks in their given order $1,\dots,T$ and, starting from the whole hypothesis space $\mathcal{W}$ of parameter vectors $w$, solves for each task the program

$$\mathcal{K}_t \leftarrow \arg\min_{w\in\mathcal{K}_{t-1}} F_t(w;D_t),\qquad \mathcal{K}_0:=\mathcal{W},$$

where $D_t$ is the dataset of task $t$ and $F_t(w;D_t)$ its empirical objective over $w\in\mathcal{W}$ (the source writes it `L_t(\bm{w};D_t)`). The set $\mathcal{K}_t$ of parameters the learner may still move in shrinks — more precisely, does not grow — task by task, and under the shared-minimizer condition it is exactly the set of settings that minimize every task seen so far: each task is fitted exactly, but only inside the settings that already fit all the earlier ones. Under the condition that all tasks share a global minimizer, it solves every task optimally, which is what "never forgets" means; without that condition the recursion can force a later task away from its own optimum, and the source gives an example where the ideal learner gets stuck at the optimal points of task 1 and fails to track the optimal points of task 2 ([[peng2023ideal]], Example 1); the source also writes that the ideal learner "can perform arbitrarily worse for certain pathological cases" without the condition, pointing back to this example for the pathology.

```quote
#### Definition 1 (The Ideal Continual Learner † , $\ICL^{\dagger}$) .

With $\mathcal{K}_{0}:=\mathcal{W}$, $\ICL^{\dagger}$ is an algorithm that solves the following program sequentially for $t=1,2,\dots,T$:

$\displaystyle\mathcal{K}_{t}\leftarrow\mathop{\rm argmin}_{\bm{w}\in\mathcal{K}_{t-1}}L_{t}(\bm{w};D_{t}).$

(2)
```

> [!notation]
> - $T$ — the number of tasks in the sequence.
> - $\mathcal{W}$ — the hypothesis space of parameter vectors $w$ shared by all tasks; the source writes it `\mathcal{W}\subset\mathbb{R}^{n}`.
> - $D_t$ — the dataset of task $t$; the source writes it `D_t`.
> - $F_t$ — the empirical objective of task $t$ on the dataset $D_t$; the source writes it `L_t(\bm{w};D_t)`.
> - $\mathcal{K}_t$ — the set of parameters the ideal continual learner may still move in after task $t$; the source writes it `\mathcal{K}_t`.

## Remarks

- The source's own dagger, written `$\ICL^{\dagger}$` in its text, marks that this definition is not yet a learner in the statistical sense; its generalization guarantees come in [[peng2023ideal]], Section 4. This note keeps the definition as stated.
- The definition asks for a lot computationally: even one step needs the whole set $\mathcal{K}_{t-1}$ of global minimizers of the previous tasks, and the source says the word "ideal" means it is not realizable at the current stage of research (Section 2.2). Approximations are the subject of the methods the source connects to it.
- The statistical version of the ideal learner minimizes the population loss of each task over the population minimizers of the earlier ones, with the data distributions $\mathcal{D}_t$ instead of datasets $D_t$ ([[peng2023ideal]], Definition 2, Eq. (13)); it is the object of the generalization theorems, not of an algorithm one can run.
- Under the shared-minimizer condition and with convex differentiable objectives on $\mathcal{W}=\mathbb{R}^n$, the same recursion is equivalent to minimizing the current task's loss subject to the gradient equations of all earlier tasks ([[peng2023ideal]], Proposition 3), and storing all data and losses recovers the feasible set ([[peng2023ideal]], Remark 1).
