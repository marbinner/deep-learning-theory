---
type: result
summary: "For real-valued observations uniform on the unit cube, a permutation-invariant distribution can be Omega(N)-wise independent with respect to it yet distinguishable after resampling noise."
rigor: proved
kind: theorem
provenance: published
source: "[[holmgren2020counterexamples]]"
locator: "Theorem 3.1"
assumes: ["[[Uniform observation on the unit cube]]"]
uses: ["[[D-wise independence]]", "[[Resampling noise operator]]"]
independent-of: [target, architecture, initialization, objective, algorithm]
shows: []
quantity: []
models: []
architectures: []
contradicts: ["[[Formal low-degree conjecture]]"]
review: draft
---

Let $\nu$ be the uniform distribution on $[0,1]^N$. For infinitely many $N$, there exists a distribution $\mu$ on $\mathbb{R}^N$ that is invariant under permutations of the $N$ coordinates and $\Omega(N)$-wise [[D-wise independence|independent]] with respect to $\nu$, and there exist a constant $\delta>0$ and a polynomial-time computable test that distinguishes $T_\delta\mu$ from $\nu$ with probability $1-o(1)$, where $T_\delta$ is the [[Resampling noise operator|resampling noise operator]]. The test is in a standard model of finite-precision arithmetic over the reals in which it can access polynomially many bits of the binary expansion of its input (Remark 3.2 of [[holmgren2020counterexamples]]).

```quote
#### Theorem 3.1 .

The following holds for infinitely many $n$. Let $\Omega=\mathbb{R}$, and $\nu=\mathrm{Unif}([0,1]^{n})$. There exists a distribution $\mu$ on $\Omega^{n}$ such that $\mu$ is $S_{n}$-invariant (with $k=1$) and $\Omega(n)$-wise independent with respect to $\nu$, and for some constant $\delta>0$ there exists a polynomial-time computable test distinguishing $T_{\delta}\mu$ and $\nu$ with probability $1-o(1)$.
```

## Proof

The source builds $\mu$ from a Reed–Solomon code: each coordinate encodes a pair of a random index and a field symbol, so $\mu$ is permutation-invariant, and the dual distance of the code makes it $\Omega(N)$-wise independent with respect to $\nu$. A decoder recovers the codeword after the resampling noise changes a small fraction of the coordinates (Section 5.1 and Proposition 4.4 of [[holmgren2020counterexamples]]).

## Remarks

- The source writes the number of coordinates as `n`, the alphabet as `\Omega=\mathbb{R}`, and permutation invariance as `S_n`-invariance; this note writes $N$ and uses words, because $n$ is the number of training examples and $\Omega$ is an order of growth in this wiki.
- The construction encodes a large block of data in each real coordinate, and the resampling noise operator leaves many such blocks untouched (Remark 3.3 of [[holmgren2020counterexamples]]). The source also gives a binary counterexample without the symmetry assumption (Theorem 3.4).
