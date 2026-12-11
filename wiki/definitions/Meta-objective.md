---
type: definition
kind: object
summary: "The loss by which a meta-learner is scored: the expected loss on the test points of tasks drawn from the distribution over tasks, after the inner-loop adaptation."
source: "[[nichol2018first]]"
locator: "Section 2, Eq. (1)"
review: draft
---

A **meta-objective** is the expected loss on new tasks of a distribution over tasks, evaluated after the learner has adapted to each task. For an update operator $U_{\tau_{\mathrm{task}}}$ that maps the parameters $\theta$ to the parameters after adapting to the task $\tau_{\mathrm{task}}$, it is

$$\min_{\theta}\; \mathbb{E}_{\tau_{\mathrm{task}}}\left[ \ell_{\tau_{\mathrm{task}}}\left(U_{\tau_{\mathrm{task}}}(\theta)\right) \right],$$

and when the adaptation uses the train points $S_{\mathrm{train}}$ of a task while the loss is computed on its test points $S_{\mathrm{test}}$,

$$\min_{\theta}\; \mathbb{E}_{\tau_{\mathrm{task}}}\left[ \ell_{\tau_{\mathrm{task}},\mathrm{test}}\left(U_{\tau_{\mathrm{task}},\mathrm{train}}(\theta)\right) \right].$$

```quote
find an initial set of parameters, $\phi$, such that for a randomly sampled task $\tau$ with corresponding loss $L_{\tau}$, the learner will have low loss after $k$ updates. [...] MAML solves a version of Equation 1 that makes on additional assumption: for a given task $\tau$, the inner-loop optimization uses training samples $A$, whereas the loss is computed using test samples $B$. This way, MAML optimizes for generalization, akin to cross-validation.
```

> [!notation]
> - $U_{\tau_{\mathrm{task}}}$ — the adaptation operator of task $\tau_{\mathrm{task}}$: the map from the parameters to the parameters after $k$ updates on data sampled from $\tau_{\mathrm{task}}$.
> - $\tau_{\mathrm{task}}$ — a task drawn from a distribution over tasks.
> - $S_{\mathrm{train}}$, $S_{\mathrm{test}}$ — the train and the test samples of a task: the points the inner loop adapts on, and the points the loss is computed on.

## Remarks

- The source writes the initial parameters as `phi`, the adaptation operator as `U`, the task loss as `L_{\tau}`, and the train and test samples of a task as `A` and `B`. This note writes the parameters $\theta$, the wiki's symbol for all trainable parameters, and writes the source's task symbol as $\tau_{\mathrm{task}}$, because a bare task symbol is a plain symbol elsewhere; the loss $\ell_{\tau_{\mathrm{task}}}$ of task $\tau_{\mathrm{task}}$ is the loss of a [[Task]], written with the wiki's $\ell$.
- The expectation is over tasks drawn from the distribution over tasks; a finite meta-training set replaces it by an average, and the source's Eq. (1) is written with a task sampled at random.
- The meta-objective is the objective that the statements of this page analyse; what a minimizer of it looks like, and whether the meta-training data determine one, are the questions the page states answers for.