---
type: open-problem
summary: "In tensor PCA, how much initial correlation with the planted direction lets gradient descent reach the statistical recovery threshold?"
home: "[[Open problems]]"
prerequisites: []
status: open
review: draft
---

> [!open]
> In the [[Spiked tensor model]] of order $k$, at which signal-to-noise ratio $\beta$ does an iterative method that starts from a random vector on the sphere first reach an estimate whose correlation with the planted vector $v^\star$ is bounded away from zero, and how does that ratio compare with the threshold of the statistical and of the efficient estimator?

## The question

No paper states this question as a single conjecture, so the page states no conjecture of its own. What is missing is a theorem about an algorithm that starts from a random vector: a signal-to-noise ratio below which no iterative method that starts far from the planted direction reaches it, and one above which some such method does. The source that introduces the model comes closest, and it stops short of both halves. It proves a bound on the loss of the iteration that holds only when the start already correlates with the planted vector, and it computes by hand the ratio at which a random start would have the correlation that condition asks for ([[montanari2014statistical]], Theorem 6 and Section 4.1). The second half is exact for one algorithm, approximate message passing: for $\beta>\omega_k$, Theorem 7 gives the strength $\gamma$ of the side information at which convergence happens, namely $\gamma>\sqrt{1/\varepsilon_k(\beta)-1}$, and without side information the source says the iterate "remains essentially orthogonal to $\mathbf{v_0}$, for any fixed number of iterations" (Section 5).

The question is asked here in the terms of the hub that plans it, which asks how much initial correlation with the planted direction lets gradient descent reach the statistical recovery threshold. Two corrections to that wording are needed before the question can be answered. First, the iterative methods the source analyses are [[Tensor power iteration]] and [[Approximate message passing on a spiked tensor]], neither of them gradient descent: the step of power iteration multiplies the current vector by the observed tensor and renormalizes, and no statement on this page is about gradient descent on the objective $\langle T, v^{\otimes k}\rangle$ of [[Tensor PCA]] on the sphere. The one result below on gradient steps reads a new noisy tensor at every step, which is another observation model. Second, the threshold that the source compares with is not the statistical one alone: the statistical threshold is a constant in the dimension ([[No estimator recovers a spiked tensor below a constant signal-to-noise ratio]] and [[The maximum likelihood estimator of a spiked tensor recovers the spike above a constant signal-to-noise ratio]]), and the question is where an iterative method from a random start first reaches a correlation bounded away from zero relative to those two.

The source's own picture of why the question is hard is the landscape: the objective has exponentially many local maxima on the sphere, and a local method "do[es] not converge to a good estimate of $\mathbf{v_0}$ unless it i[s] initialized within the 'basin of attraction' of $\mathbf{v_0}$" (Section 2.1, quoting the statistical-physics prediction of [[montanari2014statistical]], Section 2.1). The question is then what a random start's correlation with the planted direction has to be for the iteration to leave the neighbourhood of the bad critical points, and how large $\beta$ has to be for a random start to have that correlation at all.

## What is known

**The statistical threshold is a constant, and the efficient estimator sits above it.** Below a constant that depends on the order only, no estimator of any computational cost recovers the planted vector:

![[No estimator recovers a spiked tensor below a constant signal-to-noise ratio]]

Above a constant of order $\sqrt{k\log k}$, the maximum likelihood estimator — which is not computable in general — attains a loss of order one over the ratio:

![[The maximum likelihood estimator of a spiked tensor recovers the spike above a constant signal-to-noise ratio]]

The two together locate the information-theoretic threshold between constants of the order alone.

**The polynomial-time estimator needs a ratio that grows, and by how much is conjectured.** Tensor unfolding, the matricization of the tensor followed by matrix PCA, succeeds above a power of the dimension:

![[Tensor unfolding recovers the spike above a polynomial signal-to-noise ratio]]

The exponent of that proof is conjectured not to be sharp:

![[Tensor unfolding succeeds exactly above the dimension to the power (k minus 2) over 4]]

For tensors of order three under symmetric noise, a randomized block modification of unfolding reaches the conjectured rate, though not the plain unfolding and only as a sufficient condition:

![[Randomized block unfolding recovers a symmetric order-three spiked tensor above the dimension to the power one quarter]]

**An iterative method from a start that already correlates succeeds.** This is the theorem that gives the question its shape: power iteration reaches a bounded loss once the ratio is large enough and the start already has the correlation the theorem asks for.

![[Tensor power iteration reaches a small loss once the signal-to-noise ratio and the initial correlation are large enough]]

The condition on the start is [[Initial correlation of a power iteration start]], and the theorem gives no procedure that produces it: the source writes that "in general we cannot assume that an initialization satisfying the conditions of Theorem 6", and that power iteration is therefore "not a practical solution to the tensor principal component problem" (Section 4.1).

**A random start needs a ratio that grows.** Comparing the correlation of a uniform vector on the sphere with the condition of the theorem above gives the ratio at which a random start has a chance:

![[A uniform initialization of tensor power iteration needs a growing signal-to-noise ratio]]

The source proves the sufficient condition with exponent $(k-1)/2$ and its heuristic suggests $(k-2)/2$; for tensors of order three the two are $d$ (that is, $d^1$) and $d^{1/2}$.

**With side information, the same question has an exact answer.** Given a noisy linear measurement of the planted vector, [[Approximate message passing reaches a small loss if and only if its initial correlation exceeds the threshold its state evolution computes]] says exactly which strength of that measurement lets the algorithm reach a small loss, and says that below it the algorithm does not reach a small loss; without side information, the source says the iterate remains essentially orthogonal to the planted vector for any fixed number of iterations. The side information it needs is [[Noisy side information for a spiked tensor]], and the algorithm is [[Approximate message passing on a spiked tensor]]. This is the converse of the power iteration theorem, and it is the only exact threshold on an algorithm's starting correlation in the source: it says which side information makes the algorithm converge. (The source also states an exact threshold for tensor unfolding under asymmetric noise and even order, Section 3.2.)

**With a fresh copy at every step, the role of the start is known for SGD.** [[benarous2022highdimensional]] changes the observation model: at each step the algorithm reads a new noisy copy of the tensor and takes one gradient step on it ([[A fresh noisy copy of the planted tensor at every step]]). A run takes order $d$ steps. The average of order $d$ copies is one tensor of [[Spiked tensor model]] with a ratio of constant order, so the amount of information is that of the statistical threshold. In the limit $d \to \infty$ the overlap with the planted vector follows an explicit equation:

![[Online SGD on noisy copies of a planted tensor follows two equations with a critical signal strength]]

For $k \ge 3$ this answers the question about the start in this model. Above the critical strength there is an overlap $s_2$ of constant order that separates the starts: for weights whose orthogonal part has squared norm one, SGD loses the planted vector from a smaller overlap and keeps it from a larger one. The value of $s_2$ falls to zero with the constant of the learning rate. A random start has an overlap of order $d^{-1/2}$, which is pulled back towards zero for every fixed $\beta$ if $k \ge 3$, and pushed away from zero if $k = 2$, $\beta > 1$ and $\eta d \to 1$ ([[From a random start the overlap with a planted matrix follows a linear diffusion that turns unstable at a critical signal]]). Both statements are for order $d$ steps. They do not carry over to the question of this page, where one tensor is given and every step sees the same noise.

**What the source observes.** The source's Section 6 reports three things: that power iteration with a random start performs worse than every method that uses unfolding, and the gap widens with the dimension; that the two iterative algorithms behave very closely in its experiments; and that starting power iteration from the estimate of unfolding — a warm start — gives an algorithm with the threshold of unfolding and a better accuracy above it, which the source's simulations show for $k = 3$ at dimensions up to $800$ (Figure 1), while Figure 2 (right panel) checks the threshold scaling of tensor unfolding, at $d$ of the order of $50$.

## What a solution would have to show

The page frames the open problem as the gap between two results of the source: the sufficient condition of [[Tensor power iteration reaches a small loss once the signal-to-noise ratio and the initial correlation are large enough]] and the exact threshold of [[Approximate message passing reaches a small loss if and only if its initial correlation exceeds the threshold its state evolution computes]]. The source sets the message-passing statement as a converse to Theorem 6 and also notes that the two iterative algorithms behave very closely in its experiments (Section 6.2); the question here is what a theorem bounding the loss or failure of power iteration from a random start would add. Concretely it would have to reach what none of the above gives:

- a lower bound that holds for an iterative method from a start whose correlation with the planted vector is of the order a uniform draw on the sphere has, $d^{-1/2}$: no such method reaches a correlation bounded away from zero below a ratio that grows with the dimension. The source proves nothing of the kind: it proves a sufficient condition with exponent $(k-1)/2$ and suggests $(k-2)/2$ by a heuristic computation, neither a proof that no other start or method works.
- an upper bound for a method that starts from a random vector and does reach a bounded loss, at a ratio the lower bound allows: the warm start of the source's Section 4.2 has the threshold of unfolding and is simulated, but no theorem on this page bounds its loss, and the ratio it needs is not proved to be the one of unfolding.
- a statement that says what the initial correlation has to be, as a function of the dimension and of the order, for the method to converge — the quantity the hub's question asks for — rather than a ratio at which a particular sufficient condition happens to hold. [[Initial correlation of a power iteration start]] is such a condition and not such a statement: it is sufficient, the source's own heuristic says the exponent "can at best [be] replaced by $-1/(k-2)$", and it says nothing about a start that does not meet it.

The conjecture above covers where unfolding stops working, and the message passing theorem covers one algorithm with side information. A solution that only extended either would not answer the question, which is about the start the problem itself supplies: a vector drawn at random, with no side information and no estimate from the tensor.

## Approaches tried

**The landscape argument.** [[montanari2014statistical]] read the difficulty of the problem off the geometry of the objective: the random cost function on the sphere has exponentially many local maxima, at values below the operator norm of the noise. The source guesses that the local maxima keep a local method from converging unless it starts in the basin of $\mathbf{v_0}$, and writes that "the analysis in the next sections confirms this intuition" (Section 2.1, from the statistical-physics prediction of the spherical $p$-spin model). It stopped at the guess and the confirmation: no theorem on this page bounds the size of the basin of the planted vector, and the count of local maxima says nothing about which of them a given start reaches.

**The hand-computed threshold for a random start.** The source computes the correlation of a uniform vector on the sphere, of order $d^{-1/2}$, and compares it with the sufficient condition of its Theorem 6 to get the ratio at which a random start would have a chance: $\beta \ge (2d)^{(k-1)/2}$ times the operator norm of the noise tensor, and $\beta \gtrsim d^{(k-2)/2}$ by its own heuristic (Section 4.1). The comparison yields a sufficient condition for success with positive probability, $\beta \ge (2d)^{(k-1)/2}\lVert Z \rVert_{\mathrm{op}}$, and proves no lower bound; the source's heuristic lowers the exponent to $(k-2)/2$. Its simulations of Section 6.2 confirm the scaling $\beta\gtrsim d^{1/2}$ for power iteration and $\beta\gtrsim d^{1/4}$ for unfolding at $k = 3$, for $d$ of the order of $50$, and a simulation is no proof.

**Limit equations for online SGD.** [[benarous2022highdimensional]] follows two numbers, the overlap and the norm of the rest, for SGD that reads a new copy of the tensor at each step. In high dimension they obey a closed equation, from which the stable points and the start they need can be read off. The approach stops at order $d$ steps and at fresh noise. With one tensor the iterates depend on its noise, and two numbers no longer close. [[Effective dynamics of summary statistics]] describes the method and what replaces the equation when data are reused.

**The warm start.** Because unfolding needs a smaller ratio than power iteration, the source suggests starting power iteration from the estimate of unfolding, and simulates it: the warm start has the threshold of unfolding and a better accuracy above it, and the two iterative algorithms behave very closely in its experiments (Sections 4.2 and 6). The source bounds the loss of the unfolding estimate itself (Theorem 4, and Theorem 5 for the two-step recursive unfolding at even order under asymmetric noise), but it does not analyze that estimate as an initialization for power iteration, and no theorem bounds the loss of the warm start.

**Side information as an exact answer.** With a noisy linear measurement of the planted vector given, the source characterizes exactly which strength of that measurement lets approximate message passing converge, through the state evolution of the algorithm (Section 5, Proposition 5.1 and Theorem 7), and its Section 6.3 simulates the case in which the measurement is a second spiked object and its leading eigenvector starts the algorithm. It is the only exact threshold on a start in the source, and it is a threshold on data the algorithm is handed, not on a start the algorithm produces: the side information is an observation of the planted vector, and no statement on this page says how to obtain one from the tensor alone.

> [!notation]
> - $T$ — the observed tensor.
> - $v^\star$ — the planted unit vector.
> - $\beta$ — the signal-to-noise ratio of the observed tensor. In the model with a fresh copy at every step it is the ratio of one copy, whose noise is larger by a factor of order $\sqrt d$.
> - $\omega_k$ — the signal-to-noise ratio above which the state evolution of approximate message passing has a fixed point above zero, of order $\sqrt{\mathrm{e}\,k}$.
> - $\gamma$ — the strength of the side information, the scale of the noisy linear observation of the planted vector.
> - $\varepsilon_k(\beta)$ — the largest solution of $(1-\varepsilon)^{k-2}\varepsilon = \beta^{-2}$.
> - $Z$ — the symmetric Gaussian noise tensor of the spiked tensor model.