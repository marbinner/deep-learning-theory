---
type: open-problem
summary: "How many clusters of memories can an associative network store while reliably retrieving individual patterns within each cluster?"
home: "[[Open problems]]"
prerequisites: []
status: open
review: draft
---

> [!open]
> For an associative network whose stored memories come in clusters of mutually correlated patterns, is there a sharp relation — or a sharp threshold — between the number of clusters, the number of patterns per cluster, their within-cluster correlation and the dimension, above which a query can no longer retrieve an individual pattern rather than the mean of its cluster?

## The question

No source states this question as a conjecture with a single precise hypothesis. What follows is the question the sources leave, stated so that an answer could be recognized, in the two settings where the sources make it precise: the planted-retrieval model of [[park2026multiplicity]] and the block-structured memories of [[schimmenti2026bifurcation]].

The setting is fixed by the first of them. Memories are stored as patterns whose query–key scores form clusters: [[Gaussian distractor scores in supplied clusters|Gaussian distractor scores in supplied clusters]] gives $M_{d}$ clusters of $\mathrm{K}_{d}$ tokens each, the number of clusters and the number per cluster growing exponentially in the dimension $d$ at rates $\alpha_{1}$ and $\alpha_{2}$, and the score of a token with within-cluster correlation $\rho$ to the others of its cluster. Retrieval of an individual pattern means that the attention mass of one planted item tends to one in probability — the item is retrieved, not merely its cluster. The question is what the largest number of clusters $\alpha_{1}$, or equivalently the largest total number of patterns at the exponential growth rate $\alpha_{1}+\alpha_{2}$, is at which individual patterns are still reliably retrieved as $\rho$ and $d$ vary, and how the answer depends on $\rho$.

> [!notation]
> - $M_{d}$ — the number of clusters of stored memories, as in [[Gaussian distractor scores in supplied clusters]].
> - $\mathrm{K}_{d}$ — the number of tokens in every cluster, as in [[Gaussian distractor scores in supplied clusters]].
> - $\alpha_{1}$ — the exponential growth rate of the number of clusters, as in [[Gaussian distractor scores in supplied clusters]].
> - $\alpha_{2}$ — the exponential growth rate of the multiplicity within a cluster, as in [[Gaussian distractor scores in supplied clusters]].
> - $\rho$ — the correlation between the scores of two tokens of the same cluster, as in [[Gaussian distractor scores in supplied clusters]].
> - $\Delta_{i}$ — the separation of the stored pattern $x_i$ from the others, as in [[Stored patterns separated]].

Two candidate answers are already in hand, and they pull in different directions.

- **The count forces the geometry.** [[Patterns in blocks of equal overlap|Patterns in blocks of equal overlap]] says that once the stored patterns are correlated in blocks, the fixed points of a modern Hopfield network localize block by block as the inverse temperature grows ([[Block-structured memories of a modern Hopfield network localize their fixed points block by block]]), and the continuous model of [[ramsauer2020hopfield]] says that some vectors similar to each other and well separated from all the others give a metastable state near the similar vectors rather than a fixed point near each pattern ([[ramsauer2020hopfield]], "Metastable states and one global fixed point"). In the block model the two transitions are governed by the block ratio and the block size — the source's free energies (S49)–(S51) contain $K$, $\alpha$ and $M$ — and no source says at which cluster count individual patterns become unretrievable in this setting.
- **The thresholds are computable, but for a planted item.** [[The retrieval threshold of attention to a planted item with clustered distractors]] computes the sharp retrieval threshold of ordinary softmax against exponentially many clustered distractors, and [[Count correction cannot lower the retrieval threshold below the square root of twice the cluster growth rate]] and [[Averaging the scores within a cluster lowers the retrieval threshold below the count-correction threshold]] give two corrections with different sharp thresholds, $\sqrt{2\alpha_{1}}$ and $\sqrt{2\rho\alpha_{1}}$. These are thresholds for retrieving one planted item against many distractor clusters, not a capacity for storing many clusters of memories at once: the planted item is not one of the clusters; the source states no question about storing many clusters while retrieving their individual members, and its theory "assumes that the groups are supplied; it does not infer them from the keys" ([[park2026multiplicity]], Section 6).

A solution would have to say how these two fit together: whether the cluster count $\alpha_{1}$, the per-cluster multiplicity $\alpha_{2}$ and the correlation $\rho$ enter a single threshold for reliable retrieval of individual patterns, and what replaces the classical uncorrelated capacity when the patterns are correlated.

## What is known

The partial results are about retrieval against clustered distractors and about the fixed points of correlated memories; none of them is a capacity theorem for clustered memories.

### The planted-item model: sharp thresholds against clustered distractors

Under [[Gaussian distractor scores in supplied clusters|Gaussian distractor scores in supplied clusters]], the retrieval of one planted item against exponentially many clustered distractors is decided by an explicit free energy.

![[The retrieval threshold of attention to a planted item with clustered distractors]]

The threshold $F(\beta)/\beta$ of [[The retrieval threshold of attention to a planted item with clustered distractors]] is sharp: retrieval succeeds exactly when the planted signal $s$ exceeds it. How the number of clusters enters $F$ depends on $\rho$. When $\rho > \alpha_{1}/\alpha$, the free energy separates the two levels of the model — the cluster-level deviation with rate $\alpha_{1}$ and the token-level deviation with rate $\alpha_{2}$ — and the number of clusters enters the threshold through its own growth rate. When $\rho \leq \alpha_{1}/\alpha$, the parent constraint imposes no additional restriction and the free energy is $f(\beta;\alpha,1)$, that of an i.i.d. random energy model at the total rate $\alpha = \alpha_{1}+\alpha_{2}$: the two growth rates enter only through their sum, although the scores remain correlated.

Two corrections to ordinary softmax have different sharp thresholds, and the gap between them is driven by the correlation.

![[Count correction cannot lower the retrieval threshold below the square root of twice the cluster growth rate]]

![[Averaging the scores within a cluster lowers the retrieval threshold below the count-correction threshold]]

Count correction divides each cluster's weight by its supplied size and cannot go below $\sqrt{2\alpha_{1}}$, even with an adaptive temperature chosen after observing the scores; averaging the scores within a cluster first suppresses the token-specific noise and reaches $\sqrt{2\rho\alpha_{1}}$. The interval $(\sqrt{2\rho\alpha_{1}}, \sqrt{2\alpha_{1}})$ is where averaging retrieves and count correction fails. These thresholds are for retrieving one planted item against many distractor clusters, not for storing many clusters of memories.

### The fixed points of correlated memories: metastable states and block localization

For a continuous modern Hopfield network with well-separated random patterns, storage is exponential in the dimension.

![[A modern Hopfield network stores exponentially many patterns in the dimension of the associative space]]

![[The update rule of a modern Hopfield network retrieves a well separated stored pattern with one update and exponentially small error]]

Both results assume the patterns are separated: the source's capacity theorem requires the separation bound of [[Stored patterns separated]], and the one-step retrieval requires a large separation $\Delta_{i}$. When some vectors are instead similar to each other and well separated from all other vectors, the source shows that a metastable state near the similar vectors exists, and that iterations that start near it — also ones initialized by one of the similar patterns — converge to that metastable state ([[ramsauer2020hopfield]], "Metastable states and one global fixed point"; the three fixed-point cases are Figure A.1 of the source). When no pattern is well separated from the others, the iteration instead converges to a single global fixed point near the mean of all the patterns, and the source gives no threshold for how much correlation destroys individual retrieval.

The same tension appears as a bifurcation cascade in the block-structured model.

![[Block-structured memories of a modern Hopfield network localize their fixed points block by block]]

The fixed points localize inside blocks before they localize on single patterns, so there is an inverse temperature range between the two transitions in which the fixed points are supported on blocks rather than on single patterns. Whether that range is one in which the network stores the clusters but not their individual members is a reading of this page; the source does not use the words "stores" or "retrieves" for it. The source does not give the number of patterns at which individual retrieval becomes reliable, and its second transition is verified numerically rather than proved exact.

### What the classic models assume

The classical exponential-capacity results assume uncorrelated patterns.

![[A dense associative memory with exponential interaction corrects random errors of order N]]

The stored patterns are [[Patterns uniformly random binary|i.i.d. uniform]], and the source notes that other choices of patterns may be considered, citing its references [9]–[12], among them Löwe's papers on the storage capacity of Hopfield models with correlated patterns ([9], [10]). The wiki holds no note of those results; the question of correlated-pattern capacity is therefore open in the sense that no note in the wiki states an answer.

The settings differ across these results, and this page reads that spread as the shape of the gap: the threshold results are about one planted item against clustered distractors in a softmax ([[park2026multiplicity]]), the fixed-point results are about the equilibria of a modern Hopfield network with correlated memories ([[ramsauer2020hopfield]], [[schimmenti2026bifurcation]]), and the classic capacity result is about uncorrelated patterns ([[demircigil2017model]]). No result connects the number of clusters to the reliable retrieval of their individual members.

## What a solution would have to show

A solution would have to give the number of clusters of correlated memories an associative network can store, as a function of the per-cluster multiplicity, the within-cluster correlation and the dimension, above which individual patterns are no longer reliably retrieved. Concretely, from the sources in hand:

- A statement in the setting of [[Gaussian distractor scores in supplied clusters]]: a number of clusters $M_{d}$ — equivalently a growth rate $\alpha_{1}$ — such that a modern Hopfield network or a softmax attention layer storing $M_{d}$ clusters of $\mathrm{K}_{d}$ mutually correlated patterns retrieves an individual pattern of a cluster with probability tending to one, and a matching statement that retrieval fails above it. The thresholds of [[The retrieval threshold of attention to a planted item with clustered distractors]] give the sharp boundary for one planted item; what is missing is the analogous boundary when the planted item is replaced by a cluster of stored memories competing with the other clusters.
- The role of the correlation: [[Averaging the scores within a cluster lowers the retrieval threshold below the count-correction threshold]] shows the threshold moving from $\sqrt{2\alpha_{1}}$ to $\sqrt{2\rho\alpha_{1}}$ as the within-cluster scores are averaged; a capacity statement would have to say how the number of storable clusters moves with $\rho$, and whether the two-stage localization of [[Block-structured memories of a modern Hopfield network localize their fixed points block by block]] marks a phase boundary in that number.
- A statement that separates storage from retrieval: the metastable states of [[ramsauer2020hopfield]] say that some vectors similar to each other and well separated from all the others give a metastable state near the similar vectors rather than a fixed point near each pattern; a solution would have to say at which cluster count and correlation this metastable state replaces individual retrieval, connecting the separation bound of [[Stored patterns separated]] to the correlation structure.
- What the results above leave out: no source reports a number of storable clusters as a function of anything; the block-localization result gives the order of the transitions but not the temperature of the second in closed form; and the planted-item model assumes the groups are supplied and the target is a singleton ([[park2026multiplicity]], Section 6).

## Approaches tried

- **Planted-item retrieval with clustered distractors.** [[park2026multiplicity]] computes the exact two-level free energy of the distractor scores and the sharp retrieval thresholds of ordinary softmax, count correction and averaging; it stops at one planted item against the clusters, with the groups supplied from outside; its theory assumes that the groups are supplied and does not infer them from the keys (Section 6).
- **Fixed-point analysis of the convex-dual functional.** [[schimmenti2026bifurcation]] derives the stability of the uniform fixed point and the two-stage localization of the block ensemble from the spectrum of the projected Gram matrix, and verifies the first transition numerically; it does not give a closed-form second transition or a retrieval-reliability threshold, and lists annealing dynamics and basins of attraction as future work (Section VI).
- **Separation bounds for random patterns.** [[ramsauer2020hopfield]] proves exponential storage for well-separated patterns on a sphere and shows that some vectors similar to each other and well separated from all the others give a metastable state near the similar vectors; it does not quantify how much correlation destroys individual retrieval (Appendix A.1.5.4).
- **Classical capacity computations.** [[demircigil2017model]] computes capacities for i.i.d. random patterns; the correlated-pattern question is referred to earlier work on Hopfield models with correlated patterns (Löwe 1998, 1999, cited as references [9] and [10] of [[demircigil2017model]]), which this wiki has not opened.