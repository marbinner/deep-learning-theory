---
type: result
summary: Pairwise distances between unlabeled vertices reveal coordinate lines. A finite occupancy calculation bounds the extra probability of failure from recovering the basis.
rigor: proved
kind: theorem
assumes: ["[[One noisy signed feature from an orthogonal family]]", "[[Squared loss]]", "[[Uniform Boolean inputs]]", "[[Largest empirical correlation over a finite feature list]]"]
independent-of: [regime]
quantity: ["[[Fraction of predictable squared loss recovered]]"]
uses: ["[[Fraction of predictable squared loss recovered]]", "[[A sample threshold for learning a hidden signed feature]]", "[[On the Boolean cube the third moment finds a hidden linear or cubic feature]]"]
models: ["[[Sparse parity]]"]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-14"
about: ["[[Sparse parity]]"]
review: draft
---

Rotate the inputs in the [[On the Boolean cube the third moment finds a hidden linear or cubic feature|singleton and triple task]] by a fixed unknown orthogonal matrix $A$. For every pair of observed inputs at Euclidean distance two, take the line through their difference vector. If at least $d-1$ distinct lines appear, complete to an orthonormal basis and choose either orientation on each line. Otherwise return the zero predictor.

On recovery, express the inputs in this basis and run the [[Largest empirical correlation over a finite feature list|correlation search]] over singletons and triples. Let $C$ denote the finite lower bound in the [[A sample threshold for learning a hidden signed feature|threshold theorem]]. With $E_n$ the probability of seeing no edge along one specified coordinate, the probability of [[Fraction of predictable squared loss recovered|recovering more than half the available gain]] is at least

$$\max\{0,C-d E_n/2\}.$$

There is a finite recursion for $E_n$. Start with $q_{0,0}=1$ and all other initial entries zero. For $0\le j\le 2^{d-1}$ take

$$q_{i+1,j}=q_{i,j}\frac{j}{2^d}
+q_{i,j-1}\left(1-\frac{2(j-1)}{2^d}\right),
\qquad E_n=\sum_j q_{n,j},$$

using zero outside the stated index range.

> [!notation]
> - $A$ — orthogonal map from the latent cube.
> - $C$, $E_n$ — finite search lower bound and probability of missing a specified edge direction.
> - $q_{i,j}$ — probability of avoiding that edge direction while visiting exactly $j$ distinct vertices in $i$ draws.

## Proof

Squared distances between vertices are four times the number of differing coordinates. Hence each detected line is an actual rotated coordinate axis. Orthogonality determines the final line from any $d-1$. The recovered signs and permutation can depend on the inputs. They preserve the set of signed singleton and triple functions. On the strict winning event used in the threshold lower bound the resulting fitted function is unchanged, even if the tie rule differs elsewhere.

For one specified direction, the vertices partition into disjoint pairs of neighbors. Given $j$ visited vertices and no such edge, a new draw repeats a vertex with probability $j/2^d$ and completes a forbidden pair with that same probability. The other possibilities add a distinct vertex without completing a pair. This proves the recursion. The expected number of missing directions is $dE_n$. Failure of basis recovery requires at least two missing directions. Markov's inequality and subtraction from the strict winning probability prove the bound. No independence between recovery and scoring is assumed. ∎

## Remarks

For any one pair of independent draws the probability of an edge in a specified direction is $2^{-d}$. The expected number of observed edge pairs in all directions is $\binom n2 d/2^d$. If this tends to zero, even one edge is unlikely. This procedure for learning an orientation does not preserve the logarithmic sample scale in high dimension. That limitation is specific to the procedure.
