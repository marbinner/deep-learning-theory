---
type: open-problem
summary: "How far back must one differentiate to recover the direction of the full gradient when rare transitions carry most of the learning signal?"
home: "[[Open problems]]"
prerequisites: []
status: open
review: draft
---

> [!open]
> On a recurrence trained by truncated backpropagation through time, is there a truncation length $C$ and a bound $\delta < 1$ such that every parameter of the network has an estimate of the full gradient whose relative bias is at most $\delta$, uniformly over the training run?

> [!notation]
> - $C$ — the truncation length, as in [[Truncated backpropagation through time]].
> - $\hat g_C(\theta)$ — the estimate of the full gradient at the parameters $\theta$, backpropagated $C$ steps.
> - $g(\theta)$ — the full gradient of the objective at the parameters $\theta$.
> - $\delta$ — the bound on the relative bias of the estimate.

## The question

Truncated backpropagation through time ([[Truncated backpropagation through time]]) runs the backward pass of backpropagation through time only inside each subsequence of a recurrent network: the hidden state is carried from one subsequence to the next, but the error signal is not, so a parameter at step $t$ receives gradient only from the losses of the subsequence that contains $t$, from step $t$ up to the end of that subsequence. The full gradient sums the effect of every parameter on every later loss, and the dropped terms are the ones from losses of later subsequences, carried back by the products of the step Jacobians between them.

The question this page asks is whether the direction of the estimate can be recovered at a small truncation length. Fix a recurrence trained on an additive per-step objective, and write $\hat g_C(\theta)$ for the estimate truncated at $C$ steps and $g(\theta)$ for the full gradient. The question is: is there a truncation length $C$, small compared with the length of the sequence, and a $\delta < 1$ such that for every parameter $\theta$ the estimate has relative bias at most $\delta$,

$$\lVert \mathbb{E}\,[\hat g_C(\theta)] - g(\theta) \rVert \le \delta \, \lVert g(\theta) \rVert ?$$

No paper states this question in this form. [[aicher2019adaptively]] answers it under an assumption: if the expected norm of the backpropagated gradient decays geometrically for lags past a fixed value (its assumption (A-1), [[Gradient norms decay geometrically in expectation for large lags]]), then the relative bias is bounded by a term that decays geometrically in $C$, so a small $\delta$ is reached at a small $C$ ([[The bias of truncated backpropagation through time decays geometrically with the truncation length]]). What is missing for a precise statement is a condition on the recurrence itself — on its weights, its activation and its input distribution — that replaces (A-1), or a proof that (A-1) holds whenever the recurrence learns long-term dependencies. The experiment of [[tallec2017unbiasing]] shows the question has content: on a recurrence whose influence balances across lags, a fixed truncation diverges for every length tried, up to $200$ steps ([[A recurrence with long-delayed influence defeats a fixed truncation]]).

## What is known

The bias of the truncated estimator is the sum of the dropped terms, each a product of the step Jacobians between the parameter's step and a loss more than $C$ steps later. When those products explode the bias is unbounded; when they vanish the bias is small; and when the gradient decays too rapidly the recurrence cannot learn long-term dependencies at all ([[aicher2019adaptively]], Section 2.2).

Under a geometric decay of the backpropagated gradient in expectation, the bias is bounded and decays geometrically with the truncation length:

![[The bias of truncated backpropagation through time decays geometrically with the truncation length]]

A bounded relative bias costs a convergence rate: stochastic gradient descent with an estimate whose relative bias is at most $\delta < 1$ converges at the rate of the unbiased case times $(1 - \delta)^{-1}$:

![[Stochastic gradient descent with bounded relative bias converges at a rate that degrades by one over one minus the bias]]

Together the two bound the bias at a fixed parameter, and bound the rate of an estimator whose relative bias is bounded there. The paper's adaptive scheme (Section 4) turns the bound into a truncation length chosen during training; its total computational cost is $O(T)$, since the $O(K)$ time of one truncated pass is paid at $O(T/K)$ steps per epoch, plus $O(\alpha R)$ for the $\alpha$ updates of the length per epoch (Section 4.4).

The other route removes the bias instead of bounding it. Drawing the truncation points at random and multiplying the carried error by the inverse of the probability of no truncation makes the estimate unbiased for the full loss, for any choice of the truncation probabilities:

![[Randomizing the truncation length with compensation factors removes the bias]]

The unbiasedness costs variance: the accumulated compensation factors grow inside a subsequence, and the source's choice of a polynomial tail for the subsequence lengths keeps the accumulated factors growing polynomially, and their product with the geometrically decaying dynamics stays bounded ([[tallec2017unbiasing]], Section 4). The estimate is stochastic; on the deterministic influence-balancing task of Section 6.1 the source says a stochastic scheme cannot converge faster than $O(t^{-1/2})$, while a deterministic one that converges does so geometrically, and notes that the difference would disappear with noisy targets or a noisy system.

What fixed truncation does to training, where the influence of a parameter arrives after the truncation length, is divergence:

![[A recurrence with long-delayed influence defeats a fixed truncation]]

The source says the bias makes the estimate "ill-balance temporal dependencies and estimate the overall gradient with a wrong sign", and that reducing the learning rate does not prevent the divergence; at the largest truncation length, $200$, the run finally converges, and faster than the stochastic unbiased estimator, because the problem is deterministic. On character-level Penn Treebank the unbiased estimator slightly outperforms truncated backpropagation, reaching 1.40 bits per character against 1.43 for the truncated estimate.

## What a solution would have to show

A solution answers the question in one of two ways.

A positive answer is a condition on the recurrence — on its weights, its activation and its input distribution — under which the relative bias of the truncated estimate is at most $\delta < 1$ at a truncation length $C$ that is small compared with the length of the dependencies the task needs, uniformly over the training run. The condition must not force the recurrence to forget: the stable-training restriction of Miller and Hardt (2019), which [[aicher2019adaptively]] contrasts with its (A-1), prevents the recurrence from learning long-term dependencies. Under such a condition, [[Stochastic gradient descent with bounded relative bias converges at a rate that degrades by one over one minus the bias]] then gives the rate.

A negative answer is a recurrence, and a task on it, on which the relative bias of the truncated estimate stays above one for every truncation length below the length of the dependencies the task needs — the influence-balancing recurrence of [[A recurrence with long-delayed influence defeats a fixed truncation]] is the shape of such an example, and its divergence below the length the influence needs, and the sign error the source attributes to the bias, are the shape of its consequence.

What the results above leave out of both answers: the bias bound of [[The bias of truncated backpropagation through time decays geometrically with the truncation length]] is at a fixed parameter and under (A-1), which the source checks empirically at the best parameters but does not prove holds during training; the convergence theorem bounds the best iterate's gradient norm, not which iterate is best, and the source leaves the random stopping time and the variance reduction to future work; the unbiased estimator removes the bias but says nothing about which truncation probabilities make its variance small.

## Approaches tried

**Bound the bias under a decay condition** ([[aicher2019adaptively]]). The paper formalizes the heuristic that the backpropagated gradient decays rapidly beyond the memory of the network into assumption (A-1), bounds the bias of the truncated estimator under it (Theorem 1), proves a convergence rate for stochastic gradient descent with bounded relative bias (Theorem 2), and adapts the truncation length during training to keep the estimated relative bias below a tolerance (Algorithm 1). The bound is at a fixed parameter, the decay is checked empirically at the best parameters, and the estimator of the decay rate is heuristic — in high-dimensional hidden states a few dimensions that matter little for the parameter gradient make the estimate of the decay factor close to one (Section 5.4). No condition on the recurrence itself replaces (A-1), and what happens when it is violated during training is a fallback to a fixed large truncation, with no bias control.

**Remove the bias by randomizing the truncation** ([[tallec2017unbiasing]]). Anticipated Reweighted Truncated Backpropagation draws the truncation points at random and compensates the carried error inside the backpropagation equation at every step, which makes the estimate unbiased for the full loss for any choice of the truncation probabilities (Proposition 1). The estimate is exact in mean, and the source's choice of a polynomial tail for the subsequence lengths keeps the accumulated factors growing polynomially, and their product with the geometrically decaying dynamics stays bounded (Section 4). On its deterministic synthetic task the estimate is stochastic and the source says its rate is no faster than $O(t^{-1/2})$, and the experiments are one synthetic recurrence and one character-level language model.

**Measure what fixed truncation does** ([[tallec2017unbiasing]], Section 6.1; [[aicher2019adaptively]], Sections 5.1 and 5.3). On the influence-balancing recurrence, fixed truncation diverges at lengths $10$ and $100$ and converges at $200$; on the copy task with $m=10$, $K=5$, below the memory, does not learn, and $K=30$, above it, converges more slowly; the expected gradient norms decay geometrically at the best parameters on both the copy tasks and on PTB and WikiText-2. These are observations at particular parameters, not theorems, and they leave the question of the direction of the estimate open.