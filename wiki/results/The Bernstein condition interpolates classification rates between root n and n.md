---
type: result
summary: In classification with the zero-one loss, the (beta, c)-Bernstein condition gives an excess-risk rate of order n to the minus 1/(2-beta), ranging from root n to n as beta rises from zero to one.
rigor: proved
kind: theorem
provenance: published
source: "[[vanerven2015fast]]"
locator: "Theorem 5.41 and Corollary 7.58 (cf. Examples 2.3 and 5.42)"
assumes: ["[[Bernstein condition]]", "[[Zero-one loss]]", "[[Finite hypothesis class]]", "[[Empirical risk minimization]]", "[[Training set drawn independently from the data distribution]]"]
independent-of: [initialization, regime]
quantity: ["[[Excess risk]]"]
about: ["[[Fast rates]]"]
review: draft
---

Consider binary classification with the [[Zero-one loss|zero-one loss]] on a [[Finite hypothesis class|finite]] [[Hypothesis class|hypothesis class]] $\mathcal{F}$, with $n$ training examples drawn under [[Training set drawn independently from the data distribution]]. Suppose that the classification decision problem satisfies the [[Bernstein condition|$(\beta,c)$-Bernstein condition]] for some $\beta\in(0,1]$ and $c\ge1$. Then, for a fixed finite class and any $\delta\in(0,1)$, with probability at least $1-\delta$ over the training sample, the [[Empirical risk minimization|empirical risk minimizer]] $\hat f_n$ has [[Excess risk|excess risk]]

$$R(\hat f_n)-R(f_{\mathcal{F}})=O\!\left(n^{-1/(2-\beta)}\right)$$

as $n\to\infty$.

The exponent increases from $1/2$ at $\beta=0$ to $1$ at $\beta=1$, where the rate is the fast rate $O(1/n)$.

```quote
Then (11) holds with $u$ of form $u(x)=Bx^{\beta}$.
This is equivalent to the standard $(\beta,B)$-Bernstein condition
(which, if $\mathcal{F}$ is well-specified, corresponds to the Tsybakov margin condition with exponent
$\beta/(1-\beta)$),
which is known to guarantee rates of
$O\left(n^{-1/(2-\beta)}\right)$.
This is consistent with the rate
$w(C/n)$ above, since if $v(x)\asymp x^{1-\beta}$, then its inverse $w$ satisfies
$w(x)\asymp x^{1/(2-\beta)}$.
```

> [!notation]
> - $\delta$ — the allowed failure probability of the bound, a number in $(0,1)$.

## Proof

The source derives the finite-class rate in Corollary 7.58. Its proof uses Theorem 5.41 to pass from the `v`-central condition to the `u`-generalized Bernstein condition with `u(x) \asymp x/v(x)` and then to an exponential moment condition on subclasses above a risk threshold; a modification of the proof of Theorem 7.56, with a union bound and inversion, gives the rate `w(5(log(1/δ) + log N)/(cn))`, where `w` is the inverse of `x \mapsto x v(x)`. Example 5.42 specializes this to `v(x) \asymp x^{1-\beta}`, where `w(x) \asymp x^{1/(2-\beta)}` and the rate is `O(n^{-1/(2-\beta)})`; Example 2.3 matches the standard `(\beta,B)`-Bernstein condition to this `v`.

## Remarks

- The source writes the constant of the Bernstein condition as `B` and uses its weakened central condition, which Example 2.3 states is equivalent to the standard $(\beta,B)$-Bernstein condition for the zero-one loss; here the constant is $c$ and the condition is assumed directly as [[Bernstein condition]].
- In well-specified classification, where the Bayes classifier belongs to $\mathcal{F}$, the source notes that the Bernstein condition corresponds to the Tsybakov margin condition with exponent $\beta/(1-\beta)$. The endpoint $\beta=1$ is the strong margin or noiseless-like case and gives the fast rate; as $\beta$ falls to zero the rate approaches the slow rate $n^{-1/2}$.
- The statement is for the finite-class setting of the survey's fast-rate theorem; the survey also states rates for classes of finite VC dimension and for intermediate weakened central conditions (Corollary 7.58). The result describes an upper bound on the excess risk of empirical risk minimization, not its optimality among all algorithms.
