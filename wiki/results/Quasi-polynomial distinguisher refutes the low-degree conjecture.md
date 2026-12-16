---
type: result
summary: "A Reed–Solomon list-decoding construction gives a symmetric planted distribution whose advantage is zero through degree almost n, which a quasi-polynomial-time test distinguishes from the uniform null after resampling."
rigor: proved
kind: theorem
provenance: published
source: "[[buhai2025quasipolynomial]]"
locator: "Theorem 2.1"
assumes: ["[[A permutation-invariant planted distribution against a uniform null on graphs or tensors]]", "[[A resampled observation of a planted graph or tensor]]"]
uses: ["[[Resampling noise operator]]"]
independent-of: [target, architecture, initialization, objective, regime]
shows: []
quantity: []
models: []
architectures: []
contradicts: ["[[Formal low-degree conjecture]]"]
about: ["[[Low-degree polynomial method]]"]
review: draft
---

Fix any integer $J\ge 2$ and a small enough constant $\varepsilon>0$, and let $\nu$ be the uniform distribution over symmetric $J$-tensors in $\{0,1\}^{M\times\cdots\times M}$. There is a distribution $\mu$ over the same space, invariant under every permutation of the $M$ coordinates, such that: (1) the degree-$\le M^{1-6\varepsilon}$ advantage of $\mu$ against $\nu$ is zero, i.e. $\mu$ is indistinguishable from $\nu$ by polynomials of that degree; (2) there is an algorithm running in time $M^{O(\log^{1/(J-1)}M)}$ that distinguishes the [[Resampling noise operator|resampled]] distribution $T_{\varepsilon}\mu$ from $\nu$ with success probability $1-\exp(-M^{1-O(\varepsilon)})$ on both sides: it decodes candidate index pairs from the resampled tensor and runs the Guruswami–Sudan list-decoding algorithm on them, accepting when a low-degree polynomial fits the decoded pairs.

> [!notation]
> - $M$ — the number of coordinates of each mode of the tensor; the source writes it `n`.
> - $J$ — the order of the tensor; the source writes it `k`, which this wiki reserves for a count.
> - $\varepsilon$ — the resampling rate of the noise operator.
> - $D$ — the degree of the polynomial used to measure the advantage.
> - $Q$ — the size of the finite field the construction codes over; the source writes it `q`.

```quote
Fix any integer $k\geqslant 2$ and small enough $\varepsilon>0$.
Let $\mathcal{Q}_{n}$ be the uniform distribution over symmetric $k$-tensors in $(\{0,1\}^{n})^{\otimes k}$.
Then, there exists an $S_{n}$-symmetric distribution $\mathcal{P}_{n}$ over symmetric $k$-tensors in $(\{0,1\}^{n})^{\otimes k}$ such that

Degree-$n^{1-O(\varepsilon)}$ indistinguishable:
$\mathsf{Adv}_{\leqslant D}(\mathcal{P}_{n},\mathcal{Q}_{n})=0$ for $D=n^{1-6\varepsilon}$.

Distinguishing algorithm after noise: there is an algorithm $\mathcal{A}$ that runs in time $n^{O(\log^{1/(k-1)}n)}$ such that
$\mathop{\bf Pr\/}_{M\sim\mathcal{Q}_{n}}[\mathcal{A}(M)=0],\mathop{\bf Pr\/}_{M\sim T_{\varepsilon}\mathcal{P}_{n}}[\mathcal{A}(M)=1]\geqslant 1-\exp(-n^{1-O(\varepsilon)})$.
```

## Proof

The source proves Theorem 2.1 in Section 2. The planted distribution $\mu$ is the codeword distribution of a Reed–Solomon-based code (Definition 2.9 for $J=2$, Definition 2.13 for general $J$): the entries of the tensor encode field elements and their evaluations under a random low-degree polynomial over a finite field of size $Q$ (the source writes the field, the polynomial and the evaluated pairs as `\mathbb{F}_{q}`, `p` and `\alpha`, `\beta`), with a random $S_M$-permutation applied at the end. The code is permutation-resilient and efficiently list-decodable (Definition 1.4, Observation 1.5), and its $(m-1)$-wise independence (Fact 2.6) gives the zero advantage up to degree $M^{1-6\varepsilon}$: any $m-1$ entries of $\mu$ are uniform (Lemma 2.10 for $J=2$, Lemma 2.14's construction for general $J$). The distinguisher (Lemma 2.11 for $J=2$, Lemma 2.14 for general $J$) guesses a list of index tuples that encode the evaluated pairs, runs the Guruswami–Sudan list-decoding algorithm (Fact 2.7) on the decoded pairs, and accepts when a low-degree polynomial fits $O(M^{1-6\varepsilon})$ of them: under the resampled planted distribution such a polynomial exists with high probability, while under the uniform null the acceptance probability is negligible.

## Remarks

- The source states the conjecture it refutes (its Conjecture 1.2) with a uniform product null, an $S_M$-invariant planted distribution, and the resampling operator, for every test in time $M^{D/\mathrm{polylog}(M)}$; for the square symmetric setting the distinguishing time $M^{O(\log^{1/(J-1)}M)}$ of the counterexample is quasi-polynomial, and whether it can be brought down to polynomial time the paper leaves open (Section 1.2).
- In the rectangular setting, where the symmetry is relaxed to independent permutations of the modes, the construction gives a polynomial-time distinguisher of $T_{\varepsilon}\mu$ from the uniform null for $3$-tensors in $\{0,1\}^{\sqrt{\log M}\times\sqrt{\log M}\times M}$ with an $(S_{\sqrt{\log M}}\times S_{\sqrt{\log M}}\times S_{M})$-symmetric planted distribution and zero advantage through degree $M^{1-6\varepsilon}$ (Theorem 2.4, Remarks 2.3); this example is not an instance of Conjecture 1.2, since it is not $S_M$-symmetric.
- The Boolean counterexample extends to the standard Gaussian null with the Ornstein–Uhlenbeck noise operator (Remark 2.2), and the paper also builds rotation-invariant non-product examples on which the conjecture's assumptions do not apply (Theorem 3.1).
- The source writes the number of coordinates as `n`, the tensor order as `k`, the planted distribution as `\mathcal{P}_{n}`, the null as `\mathcal{Q}_{n}` and the resampling operator as `T_{\varepsilon}`; this note writes $M$, $J$, $\mu$ and $\nu$, because $n$ is the number of training examples and $k$ is reserved in this wiki, and keeps the source's $T_{\varepsilon}$.
- A concurrent work shows the conjecture is true for the Boolean alphabet at order $J=1$, so together the two resolve the Boolean alphabet case of the conjecture (Section 1.1 of [[buhai2025quasipolynomial]]); the running time at order $J\ge2$ is quasi-polynomial, not polynomial.