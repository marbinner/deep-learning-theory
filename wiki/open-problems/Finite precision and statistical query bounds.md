---
type: open-problem
summary: "How accurately must a statistical query oracle answer to simulate a full training run that reuses the same examples over many epochs?"
home: "[[Open problems]]"
prerequisites: ["[[Statistical query framework]]", "[[Statistical query oracle]]"]
status: open
review: draft
---

> [!open]
> For a training run that reuses one fixed sample of $n$ examples for $T$ gradient steps at precision $\rho$, how accurately must a statistical query oracle answer, and how many queries must it allow, to simulate the run — and in particular, can a full-batch run at constant precision and polynomial model size and steps still simulate every sample-based learning method?

> [!notation]
> - $\rho$ — the gradient precision: each coordinate of the clipped gradient is rounded to a multiple of $\rho$ within $3\rho/4$.
> - $T$ — the number of gradient steps.
> - $\tau$ — the tolerance of a statistical query: the largest error of an answer.
> - $\delta$ — the additive error allowed in the risk of the simulated method.
> - $C$ — a positive constant independent of the other parameters.
> - $\mathsf{bSQ}$ — mini-batch statistical queries: statistical queries answered by independent fresh mini-batches.
> - $\mathsf{fbSQ}$ — fixed-batch statistical queries: statistical queries answered using one fixed batch in every round.

## The question

The setting is a training run that sees one finite sample and uses it repeatedly. The wiki's formalization is [[Finite-precision full-batch gradient descent|finite-precision full-batch gradient descent]]: a differentiable model with $p$ parameters is trained on a sample of $n$ examples, the same sample is used at every one of $T$ steps, and each gradient is clipped to $[-1,1]^p$ and rounded to the grid $\rho\mathbb{Z}^p$, so that $\rho=2^{-b}$ corresponds to $b$ bits of precision. The source also names the hybrid in which each step draws a random mini-batch from the fixed sample, rather than fresh examples from the population; this is the usual multi-epoch mini-batch training run ([[abbe2021power]], Section 6).

The comparison class is a [[Statistical query algorithm (definition)|statistical query algorithm]], which asks an oracle for expectations of bounded functions of an example up to tolerance $\tau$ and returns a predictor. The question asks how accurately that oracle must answer to play the role of the exact gradients in the training run, and how many queries it must be allowed, as a function of $n$, $T$, $p$ and $\rho$. This matters because statistical query lower bounds convert small tolerance and few queries into hardness for concept classes with large [[Statistical query dimension|statistical query dimension]]:

![[Statistical query dimension bounds the number of queries]]

No paper on this page states this question as a formal conjecture, and the wiki holds no conjecture for it. What the sources leave open is precise. For full-batch gradient descent, [[abbe2021power]] gives a sufficient condition on $n$, $T$, $p$ and $\rho$ for simulation by statistical queries of tolerance $\rho/8$ (Theorem 3c) and a condition on $\rho$ and $n$ for simulating any sample-based method (Theorem 3a), and it notes that the sample-size threshold in the first condition is polynomial in $T$ and $p$. It states that it remains open whether constant precision $\rho$ with $T$ and $p$ polynomial in $n$ and the input dimension can simulate every sample-based method (Section 6). It also says that analogues of Theorems 1a, 1d and 3c should hold for mini-batches drawn from one fixed training set, but it provides no details here (Section 6). What is missing for a complete answer is the exact boundary in $(n,T,p,\rho)$ — in particular the value of the optimal oracle tolerance and query count on both sides of it — together with a theorem for the fixed-training-set mini-batch protocol.

## What is known

### Full-batch gradient descent on a fixed sample

At coarse precision and with enough examples, a full-batch run is no more powerful than statistical queries at tolerance proportional to the precision:

![[Finite-precision full-batch gradient descent is simulable by statistical queries]]

In the other direction, full-batch descent at precision $\rho$ can simulate any statistical query method whose tolerance is $16\rho$ under the theorem's sample-size condition, which involves the number of queries $k$ rather than $Tp$:

![[Statistical query methods are simulable by full-batch finite-precision gradient descent]]

The source proves the conversions by passing through a fixed-batch statistical query model and taking a union bound over all adaptive query transcripts, which is why the required sample size of Theorem 3c is linear in $Tp\log(1/\rho)$ rather than logarithmic in $Tp$ ([[abbe2021power]], Section 6 and Appendix E).

At the opposite extreme, when the precision is fine relative to the sample size, full-batch descent can simulate every sample-based learning method:

![[Finite-precision full-batch gradient descent simulates PAC learning at fine precision]]

The source states that polynomially many bits of precision therefore suffice for full-batch descent to have the power of PAC learning, i.e. to equal sample-based learning for polynomial-time methods as well (Corollary 3 of [[abbe2021power]]). The source explicitly leaves open whether constant precision $\rho$ with $T$ and $p$ polynomial in the sample size and the input dimension suffices to simulate every sample-based method (Section 6).

### Mini-batch gradient descent with fresh batches

For comparison, the source proves an analogous and nearly tight characterization when the mini-batch size $B$ is the quantity that enters the precision condition, because each step draws fresh examples from the population instead of reusing one sample:

![[Finite-precision mini-batch gradient descent is simulable by statistical queries]]

![[Statistical query methods are simulable by mini-batch finite-precision gradient descent]]

![[Fine-precision mini-batch gradient descent simulates PAC learning]]

For mini-batch descent the precision threshold for simulating sample-based methods involves only the batch size $B$, not the total sample size $n$, and the coarse-precision conversion depends on $B\rho^2$ rather than on the sample size. The source leaves a gap for mini-batch descent between batch sizes $1/\rho$ and $\log(d)/\rho^2$, where it does not know where the model sits between statistical query and PAC learning (Section 7 of [[abbe2021power]]).

The statistical query conversion of coarse-precision mini-batch descent also drives a distribution-free limitation on what such a method can learn. Combining Theorem 1c with bounds on statistical query dimension and communication complexity, [[karchmer2025power]] show that a distribution-free finite-precision mini-batch learner implies that most targets in any prior admit a polynomial-dimensional random-feature representation:

![[Distribution-free finite-precision mini-batch gradient descent collapses to random features]]

The paper notes that this conclusion requires the restriction on gradient precision: for fine precision the source of [[abbe2021power]] lets mini-batch descent learn parities, contradicting the statistical query dimension bound for parities (Section 3.2 of [[karchmer2025power]]). The theorem is stated for fresh mini-batches and does not cover full-batch descent or mini-batches drawn from one fixed sample.

### Earlier finite-precision limitations

A related line of work shows that limited numerical or memory resources can prevent gradient descent from learning parities even when parities are learnable efficiently by Gaussian elimination. The wiki records one such statement:

![[Bounded-memory stochastic gradient descent fails to learn parities]]

Those statements restrict the memory per weight and the number of updated weights, or the steps, learning rate, Gaussian noise variance and overflow range of full-batch gradients. The paper claims that with enough memory and precision a carefully initialized network can learn parities ([[abbe2019provable]], Sections 1.1 and 2.3).

## What a solution would have to show

A complete answer to the question would have to determine, for full-batch gradient descent on one fixed sample of $n$ examples with $T$ steps, $p$ parameters and gradient precision $\rho$, the optimal tradeoff between the number of statistical queries and their tolerance $\tau$ that makes every such run simulable up to additive risk $\delta$. In particular, it would have to settle the constant-precision regime left open by [[abbe2021power]]: whether every full-batch method with constant $\rho$ and $T,p$ polynomial in $n$ and the input dimension can be simulated by a polynomial-time statistical query algorithm, and at what tolerance; or whether there is a sample-based problem, such as learning parities at a fixed dimension, that such full-batch descent solves while statistical queries of any fixed polynomial tolerance need super-polynomial many queries. A matching lower bound should explain why the sample-size threshold of Theorem 3c has its dependence on $T$ and $p$, and whether the factor $\log(1/\rho)$ and the linear dependence on $Tp$ are necessary.

A second part is the protocol named but not analyzed in the source: mini-batches drawn from one fixed training set at every epoch. A solution would have to say whether the precision threshold for simulating statistical queries depends on the batch size, the total sample size $n$, or both; how reuse of the same examples across steps affects the union bound over adaptive queries; and whether the resulting model sits with full-batch descent, with fresh-batch descent, or strictly between them. It would also have to address how the distribution-free random-feature limitation of [[karchmer2025power]] changes under such reuse: whether it extends to full-batch or fixed-set mini-batch runs with the same sample-size condition, or whether reusing the sample breaks the statistical query simulation and permits learning targets that fresh-batch finite-precision descent cannot.


## Approaches tried

**Mini-batch and full-batch statistical query models.** [[abbe2021power]] introduces mini-batch statistical queries ($\mathsf{bSQ}$) and fixed-batch statistical queries ($\mathsf{fbSQ}$) as intermediate models. To simulate PAC learning from a sample, it uses a sample-extraction procedure that reconstructs one labelled example from empirical averages when the precision is finer than the inverse of $8B$ or $8n$; to show that coarse-precision runs cannot exceed statistical queries, it bounds the sampling error on each batch and, for full-batch descent, takes a union bound over all adaptive queries generated by the rounded responses. The method stops at the polynomial sample-size threshold $n\rho^2>C(Tp\log(1/\rho)+\log(1/\delta))$ for full-batch descent, at the intermediate batch-size gap for mini-batch descent, and at a statement without proof for mini-batches drawn from a fixed training set (Sections 3, 6 and 7).

**Statistical query dimension and random-feature collapse.** [[karchmer2025power]] uses the coarse-precision conversion of [[abbe2021power]] to turn a distribution-free mini-batch learner into a statistical query algorithm, applies the query lower bound in terms of statistical query dimension, and proves a polynomial relation between statistical query dimension and average probabilistic dimension complexity via communication complexity. The resulting random-feature representation is existential rather than an efficient algorithm, and the argument requires fresh mini-batches, squared-loss learnability on every source distribution, and coarse precision $B\rho^2\ge\Omega(\log(Tp/\delta))$; it does not treat reusing a fixed sample or resolve the precision threshold (Sections 3 and 4 of [[karchmer2025power]]).

**Bounded memory and noise.** [[abbe2019provable]] proves failure of bounded-memory stochastic gradient descent on low-cross-predictability function distributions using an information-theoretic indistinguishability argument, and proves a related failure for full-batch gradient descent with bounded steps, learning rate and overflow range, and Gaussian noise of variance at least $2^{-d/10}$. The paper also claims that with enough memory and precision a carefully initialized network can learn parities (Sections 1.1 and 2.3).

**Where reuse matters elsewhere.** The wiki treats the sample-efficiency question for reused batches separately in [[Data reuse in multi-index learning]].
