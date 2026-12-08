---
type: result
summary: For any bounded target ReLU network, a sufficiently wide random network of twice the depth contains a weight-subnetwork that approximates it uniformly, with no training.
rigor: proved
kind: theorem
provenance: published
source: "[[malach2020proving]]"
locator: "Theorem 2.1"
assumes: ["[[Bounded target network and inputs]]"]
about: ["[[Lottery ticket hypothesis]]"]
review: draft
---

Let the target $F$ and the random network $G$ satisfy [[Bounded target network and inputs]]. For every $\varepsilon, \delta \in (0,1)$, if $G$ has width polynomial in $d$, $m$, $L$, $1/\varepsilon$ and $\log(1/\delta)$ and depth $2L$, then with probability at least $1-\delta$ there is a weight-subnetwork $\tilde{G}$ of $G$ such that

$$\sup_{x \in \mathcal{X}} \lvert \tilde{G}(x) - F(x) \rvert \le \varepsilon.$$

The number of active weights in $\tilde{G}$ is $O(dm + m^2L)$.

## Proof

In the source, Appendix A. The proof approximates each ReLU neuron of the target by two pruned neurons of the random network, using the fact that the difference between the ReLU activation $\varphi$ and its reflection is the identity, and then stacks the approximations layer by layer. Theorem A.6 is the formal version of the statement.

## Remarks

- The source writes the target width as `n`; here it is $m$ because the wiki uses $m$ for the width of a network.
- The theorem is an existence statement about expressive power. It does not give an efficient algorithm for finding the subnetwork; the source shows that weight-pruning a random network is computationally hard in the worst case (Section 2.1).
- This is the strong lottery ticket hypothesis: the subnetwork is good without any training. It is not the original lottery ticket hypothesis, which asks for a subnetwork that trains in isolation from its initialization.
