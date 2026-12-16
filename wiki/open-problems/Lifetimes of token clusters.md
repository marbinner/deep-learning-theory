---
type: open-problem
summary: "How residual connections and normalization change the time that groups of tokens remain distinct under repeated self-attention."
home: "[[Open problems]]"
prerequisites: ["[[Token dynamics as interacting particles]]", "[[Normalization layers]]", "[[Residual connection]]"]
status: open
review: draft
---

> [!open]
> Starting from tokens that form several tight groups on the sphere, how do residual connections and normalization schemes change the time that the groups remain distinct before repeated self-attention merges them into one cluster?

> [!notation]
> - $\alpha$ — the largest inner product between points in two different expanded caps, as in [[Separated token configuration]].
> - $\varepsilon$ — the cap-radius parameter, as in [[Separated token configuration]].
> - $C$ — the key matrix in the orthonormal query-key product condition of the stochastic model.
> - $r_j$ — the radial magnitude of token $j$ in the standard Gaussian initial token sample.

## The question

In the model of [[Token dynamics as interacting particles]], layers of self-attention are read as continuous time, the tokens are points on the sphere, and each token moves towards a softmax-weighted average of all tokens (the [[self-attention flow of tokens on the sphere]]). Asymptotically the tokens collapse to a single point in the regimes covered by the existing theorems, for example at every inverse temperature in three or more dimensions ([[Tokens cluster at every inverse temperature in three or more dimensions]]). The question is about the time before that collapse: when the tokens start in several groups that are separated from one another, how long do the groups stay distinct, and how does changing the normalization scheme or the residual connection change that lifetime?

A precise answer has to name the model and the scale of time. The source of the deterministic question works with [[Normalized attention dynamics|normalized attention dynamics]], where the directions of tokens on the sphere obey a common velocity field divided by a scheme-dependent speed-regulation factor, and with a [[Separated token configuration|separated token configuration]], where the initial tokens lie in spherical caps around $k$ centers with a positive separation margin. For a full transformer one would also need to specify the query, key and value matrices and whether they are fixed, tied or random, the residual step size or depth scaling, the number of heads, and whether feed-forward layers are present.

No source in the wiki states the combined question as a conjecture with a single precise hypothesis. Both the metastability theorem and the normalization analysis are for simplified models, and their papers leave different parts open: the metastability paper asks about the dynamics beyond the escape time and the staircase profile, while the normalization paper says that its convergence argument gives neither an explicit rate nor any metastability guarantees and that comparing two flows in the general case remains open ([[geshkovski2024dynamic]], [[karagodin2025normalization]]).

## What is known

### Metastable lifetime in the deterministic flow

In the deterministic [[self-attention flow of tokens on the sphere]] with identity query, key and value matrices, a separated initial configuration stays separated for an exponentially long time.

![[Tokens remain in separated clusters for an exponentially long time]]

The bound depends on the separation through $1-\alpha$ and on the inverse temperature $\beta$: for any $\mu$ with $0 < \mu < 1 - \alpha - O_{\beta,N}(1/\beta)$ and $\mu(\beta) = \Omega(1)$, the expanded caps persist until $T_2 \ge \varepsilon N^{-1}\exp((1-\alpha)\beta)$, and for all $t \in [T_1, T_2]$ once $T_1 \le 2N\exp(8\varepsilon\beta) + \mathrm{e}N\mu\beta^2/(\beta-1)$ the tokens within each cap satisfy $\lVert x_i(t) - x_j(t) \rVert^2 \le 2\exp(-\mu\beta)$. The survey [[rigollet2025mean]] describes the same picture as tokens collapsing within each group on a time of order $\beta$, remaining near a manifold of $k$-cluster configurations with an exponentially small energy gradient, and then merging in a sequence of coarsening events. Beyond the escape time, the source leaves describing the dynamics open (Section 6); on the circle it proves, for a modified unnormalized flow in which collisions are enforced (Definition 6.3) and for well-prepared initial configurations, that a time rescaling makes the energy converge to a piecewise constant staircase profile as $\beta \to \infty$ (Theorem 6.4), leaving the general higher-dimensional evolution open ([[geshkovski2024dynamic]], [[rigollet2025mean]]).

### Normalization schemes as speed regulation

In the model analyzed by the source, Post-LN, nGPT and sqrt-scaling cluster token directions asymptotically from uniform initial directions, while Pre-LN, Mix-LN and Peri-LN, from a standard Gaussian initial token sample $x_j(0) = r_j(0)z_j(0)$, either cluster or have the smallest radial growth rate vanish; normalization also changes the rate at which token directions contract. The source writes every scheme as the same normalized attention flow on the sphere with a different speed-regulation factor: Post-LN has factor one, Pre-LN divides each token's angular velocity by its growing radial magnitude, Peri-LN and nGPT use the magnitude of the attention vector, Mix-LN switches from Post-LN to Pre-LN at a time $\tau$, and sqrt-scaling divides the angular velocity by $\sqrt{t+1}$ (its speed-regulation factor is $s_j(t) = \sqrt{t+1}$) ([[karagodin2025normalization]]).

![[Post-LN, nGPT and sqrt-scaling cluster token directions asymptotically]]

![[Pre-LN, Mix-LN and Peri-LN cluster or their radial growth rate vanishes]]

![[Normalization schemes set the terminal clustering rate]]

![[The clustering rate inside a local cone depends on the normalization scheme]]

Under symmetric orthogonal initialization, the terminal rate of the pairwise cosine similarity is exponential for Post-LN, cubic-polynomial for Pre-LN, Mix-LN and Peri-LN, stretched-exponential for sqrt-scaling, and controlled by the trainable schedule for nGPT. Inside a narrow cone with arbitrary bounded query-key product, the variance proxy decays at a rate proportional to the variance for Post-LN, to the variance divided by time for Pre-LN, Peri-LN and Mix-LN, to the variance divided by $\sqrt{t}$ for sqrt-scaling, and to the variance divided by a trainable factor for nGPT. These statements are about the contraction of already-close tokens or about symmetric equiangular configurations; the source explicitly says it bounds only initial and terminal speeds, leaves the intermediate regime uncharacterized, and does not prove metastability or a general comparison of two schemes ([[karagodin2025normalization]]).

### Residual connections, step size and noise

The source of the normalization analysis observes that, because of residual connections, each layer update can be seen as a forward Euler discretization of the continuous-time ODE, which is how the layer index becomes time ([[karagodin2025normalization]]). Three later results probe different parts of the residual update.

![[Random value matrices make an antipodal pair possible for two tokens]]

![[Stochastic transformers do not show metastability numerically at large inverse temperature]]

![[An off-eigenvector cluster persists under the normalized residual update at every step size]]

In the stochastic model, the residual connection is scaled by $1/\sqrt{L}$ and followed by token-wise RMS normalization, and the value matrices are independent, identically distributed, with centered bounded entries (Assumption 1 of the source). The limit as the depth grows is an interacting-particle diffusion on the sphere driven by a common matrix-valued Brownian motion, and for two tokens with $Q^\top C = I_d$ (Assumption 2) starting with inner product strictly between $-1$ and $1$, the antipodal configuration becomes possible with positive probability exactly when $d - 2 < \cosh(2\beta)$ ([[fedorov2026clustering]]). Numerically the source reports that at large inverse temperature the stochastic dynamics converges faster than the deterministic flow and shows no metastable plateau in the parameter range tried, while leaving the stability of antipodal configurations for more than two tokens open ([[fedorov2026clustering]]).

In a different causal model, the causal self-attention flow can hold a token off the leading eigenvector of the value matrix at a hyperbolic sink, and the normalized residual update preserves that attracting fixed point for every positive step size ([[yi2026attention]]). The source states that all its statements concern the idealized dynamics (CSA): one attention head with fixed, depth-shared matrices, no feed-forward layers, no positional encoding, and tokens normalized to the sphere (Section 7).

## What a solution would have to show

A solution would have to give a quantitative definition of the lifetime of several token groups that applies across normalization schemes and residual connections, and prove matching upper and lower bounds for it. Concretely, for fixed number of tokens $N$, dimension $d$, inverse temperature $\beta$, number of initial groups $k$, and separation parameter, one would define a time at which the configuration leaves a neighborhood of the $k$-cluster manifold or at which two groups merge, and then establish how that time depends on:

- the normalization scheme, through its speed factor and radial equation, in particular whether the exponential lifetime of the Post-LN flow becomes polynomial or subexponential under Pre-LN, Peri-LN, Mix-LN, nGPT or sqrt-scaling;
- the residual connection, its scaling by the inverse square root of the depth or another step size, and whether a normalized residual update preserves hyperbolic cluster attractors for all step sizes as in the causal construction;
- random or learned query, key and value matrices, including whether the common noise of the diffusion-scaled stochastic model removes metastability or merely changes its time scale, and whether antipodal or multi-cluster configurations are stable beyond two tokens;
- the parts omitted from the toy models: multiple heads, feed-forward layers, positional encodings and training of the parameters.

An experiment could also settle part of the question: simulate the same separated initial configuration under each normalization scheme and several residual scalings, at several inverse temperatures and token counts, and measure the time until distinct clusters merge or until pairwise inner products cross a threshold, comparing with the deterministic exponential prediction and the stochastic observation that no metastability appears at large $\beta$.

## Approaches tried

- **ODE proof of metastability and slow motion on the circle.** [[geshkovski2024dynamic]] proves the exponential escape time of [[Tokens remain in separated clusters for an exponentially long time]] by ODE arguments, and separately reinterprets the flow through the interaction energy, applying the Otto–Reznikoff slow-motion framework only on the circle (Corollary 3.6). The proof assumes separated caps and identity parameter matrices; beyond the escape time the paper leaves the dynamics open, and on the circle analyzes only a modified unnormalized flow with enforced collisions and well-prepared initial configurations (Theorem 6.4).

- **Unified speed-regulation formulation of normalization.** [[karagodin2025normalization]] casts Post-LN, Pre-LN, Mix-LN, Peri-LN, nGPT and sqrt-scaling as one normalized attention flow with different speed factors, proves asymptotic clustering for Post-LN, nGPT and sqrt-scaling and clustering or vanishing radial growth for Pre-LN, Mix-LN and Peri-LN, and computes exact initial and terminal rates in the symmetric orthogonal model and local cone variance rates. The source stops at asymptotic convergence and local rates: it states that it has no explicit general rate, no metastability guarantee, no analysis of the intermediate regime, and no general comparison of two flows.

- **Equiangular and mean-field survey.** [[rigollet2025mean]] brings together the metastability picture, the equiangular reduction, the normalization speed factors and the noisy-transformer questions. It is a survey that attributes the theorems to the original papers and states the remaining questions rather than proving a lifetime result for the full model.

- **Diffusion-scaled stochastic residual model.** [[fedorov2026clustering]] derives the common-matrix-Brownian limit of deep transformers with diffusion-scaled residual updates, token-wise RMS normalization and independent random value matrices, proves the two-token single-cluster versus antipodal phase transition, and reports numerical evidence that metastability is absent at large inverse temperature. The continuous-time limit fixes the query and key matrices, omits feed-forward layers, and leaves the multi-token stability and the convergence-rate comparison as conjectures or numerical observations.

- **Causal self-attention with stable off-eigenvector clusters.** [[yi2026attention]] constructs exact equilibria of the causal self-attention flow where a token is held away from the top eigenvector of the value matrix, proves they are hyperbolic sinks, and shows they persist under the normalized residual update for every step size.
