---
type: result
summary: For any bounded target ReLU network, a sufficiently wide random network of twice the depth contains a weight-subnetwork that approximates it uniformly, with no training.
rigor: proved
kind: theorem
provenance: published
source: "[[malach2020proving]]"
locator: "Theorem 2.1"
assumes: ["[[Bounded target network and inputs]]", "[[Bias-free fully connected ReLU network]]", "[[Uniform initialization on a fixed interval]]", "[[Polynomially wide network]]", "[[Twice the depth of the target network]]"]
independent-of: [objective, algorithm]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Lottery ticket hypothesis]]"]
review: draft
---

Let the inputs and the target $F$, of depth $L$ and width $m$, satisfy [[Bounded target network and inputs]]. Let the random network $G$ be a [[bias-free fully connected ReLU network]] with a [[uniform initialization on a fixed interval]]. For every $\varepsilon, \delta \in (0,1)$, if $G$ has depth $2L$, [[twice the depth of the target network]], and is a [[polynomially wide network]], with a width polynomial in $d$, $m$, $L$, $1/\varepsilon$ and $\log(1/\delta)$, then with probability at least $1-\delta$ there is a weight-subnetwork $\tilde{G}$ of $G$, which keeps some of the weights of $G$ and sets the others to zero, such that

$$\sup_{x \in \mathcal{X}} \lvert \tilde{G}(x) - F(x) \rvert \le \varepsilon.$$

The number of active weights in $\tilde{G}$ is $O(dm + m^2L)$.

> [!notation]
> - $G$ — the random network that is pruned.
> - $\varepsilon$ — the accuracy to which the subnetwork approximates the target.
> - $\delta$ — the failure probability of the approximation statement.

```quote
Fix some $\epsilon,\delta\in(0,1)$. Let $F$ be some target network of depth $l$ such that for every $i\in[l]$ we have $\|W^{F(i)}\|_{2}\leq 1$,$\|W^{F(i)}\|_{\max}\leq\frac{1}{\sqrt{n_{in}}}$ (where $n_{in}=d$ for $i=1$ and $n_{in}=n$ for $i>1$). Let $G$ be a network of width $\mathrm{poly}(d,n,l,\frac{1}{\epsilon},\log\frac{1}{\delta})$ and depth $2l$, where we initialize $W^{G(i)}$ from $U([-1,1])$. Then, w.p at least $1-\delta$ there exists a weight-subnetwork $\widetilde{G}$ of $G$ such that:

$$\sup_{x\in\mathcal{X}}\left\lvert\widetilde{G}(x)-F(x)\right\rvert\leq\epsilon$$

Furthermore, the number of active (non-zero) weights in $\widetilde{G}$ is $O(dn+n^{2}l)$.
```

## Proof

In the source, Appendix A. The proof approximates each ReLU neuron of the target by two pruned neurons of the random network, using the fact that the difference between the ReLU activation $\varphi$ and its reflection is the identity, and then stacks the approximations layer by layer. Theorem A.6 is the formal version of the statement.

## Remarks

- The source writes the target width as `n`; here it is $m$ because the wiki uses $m$ for the width of a network.
- Nothing is trained. The statement is about the functions that the subnetworks of a random network compute, so it has no objective and no algorithm.
- The theorem is an existence statement about expressive power. It does not give an efficient algorithm for finding the subnetwork; the source shows that weight-pruning a random network is computationally hard in the worst case (Section 2.1).
- This is the strong lottery ticket hypothesis: the subnetwork is good without any training. It is not the original lottery ticket hypothesis, which asks for a subnetwork that trains in isolation from its initialization.
