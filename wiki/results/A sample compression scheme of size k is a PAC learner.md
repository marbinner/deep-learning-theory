---
type: result
summary: A learner that reconstructs its hypothesis from a few training examples and a short side message has error at most any target once the sample is large enough, with probability at least one minus the confidence.
rigor: proved
kind: theorem
provenance: published
source: "[[moran2015sample]]"
locator: "Theorem 1.2"
assumes: ["[[Sample compression scheme]]", "[[Training set drawn independently from the data distribution]]"]
independent-of: [target, architecture, initialization, objective]
quantity: ["[[Classification error]]"]
about: ["[[Compression-based generalization bounds]]"]
review: draft
---

Let $\mathcal{F} \subseteq \{0,1\}^{\mathcal{X}}$ be a concept class and let $(\kappa, \varrho)$ be a [[Sample compression scheme]] for $\mathcal{F}$ with kernel size $k$ and side information $\mathcal{J}$, of size $\beta = k + \log_2|\mathcal{J}|$. Let the training sample of $n$ examples be drawn independently from a distribution $\mathcal{D}$ on $\mathcal{X}$ under [[Training set drawn independently from the data distribution]], with the labels given by a concept $f^\star \in \mathcal{F}$. Suppose that

$$n \ge \frac{8\left(\beta \log_2(2/\varepsilon) + \log_2(1/\delta)\right)}{\varepsilon}$$

for a target [[Classification error]] $\varepsilon$ and a confidence $\delta$. Then the learning map that returns the hypothesis $\varrho(\kappa(Y,y))$ for the sample $(Y,y)$ has classification error at most $\varepsilon$ with probability at least $1 - \delta$.

```quote
and let $\kappa,\rho$ be a sample compression scheme for $C$ of size $k$. Let $d\geq 8\big(k\log(2/\epsilon)+\log(1/\delta)\big)/\epsilon$. Then, the learning map $H:L_{C}(d)\to\{0,1\}^{X}$ defined by $H(Y,y)=\rho(\kappa(Y,y))$ is PAC learning $C$ with $d$ samples, generalization error $\epsilon$ and success probability $1-\delta$.
```

> [!notation]
> - $\delta$ — the confidence: the bound holds with probability at least $1 - \delta$.
> - $\beta$ — the size of the scheme: the kernel size $k$ plus $\log_2$ of the number of elements of the side information $\mathcal{J}$.

## Proof

The source gives the proof sketch in Section 1.2. For a fixed subset $U$ of at most $k$ of the $n$ examples and a fixed element $\iota$ of the side information, the reconstruction $\varrho((U, y_U), \iota)$ is a hypothesis fixed by those examples alone, so it is independent of the labels of the other $n - |U|$ examples. If its error exceeds $\varepsilon$, the probability that it agrees with all of them is less than $(1-\varepsilon)^{n-|U|}$. There are at most $|\mathcal{J}| \sum_{j=0}^{k} \binom{n}{j}$ such pairs, so a union bound over them gives an error above $\varepsilon$ with probability at most $|\mathcal{J}| \sum_{j=0}^{k} \binom{n}{j} (1-\varepsilon)^{n-k}$, and the sample size in the statement makes this at most $\delta$. The scheme returns a hypothesis that fits the sample, and the bound says that a hypothesis which fits a large sample and was fixed by few of its examples has small error.

## Remarks

- The theorem is stated for binary labels and the 0--1 loss. The source calls the quantity the generalization error; this wiki calls it the [[Classification error]].
- The source draws the examples from a distribution on the input space, written `\mu` there; here that distribution is $\mathcal{D}$, and the labels are those of the concept $f^\star$.
- The source writes the sample size as `d`, the VC dimension of the concept class as `d` in the same paper, the size of the scheme as `k`, the concept class as `C` and the side information as `I`; here the sample size is $n$, the size of the scheme is $\beta$, the kernel size is $k$, the concept class is $\mathcal{F}$, and the side information is $\mathcal{J}$.
- The sample size in the statement depends on the target error $\varepsilon$, so the theorem is a sample-complexity statement rather than a bound on the error at a fixed sample size. Solved for the error, it says that the error is of order $(k \log_2(n/k) + \log_2|\mathcal{J}| + \log_2(1/\delta))/n$ up to the factor $\log_2(1/\varepsilon)$, which is the form in which the bound is compared with others on [[Compression-based generalization bounds]].
- The theorem holds for every sample compression scheme, whatever concept class it is for, and it says nothing about how the scheme is found. The source constructs a scheme whose size is exponential in the VC dimension for every class of finite VC dimension, which makes the bound non-vacuous only at sample sizes exponential in that dimension.
- The source attributes the theorem to Littlestone and Warmuth and restates it with a proof sketch; the result itself is not new in this paper.
