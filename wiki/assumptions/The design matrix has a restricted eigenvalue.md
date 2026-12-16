---
type: assumption
summary: Multiplying a sparse vector by the projection onto the columns of the design matrix produces a vector of small norm, a restricted eigenvalue condition on the design of the mismatched regression.
axis: data
source: "[[mazumder2022linear]]"
locator: "Assumption 3.1(3)"
review: draft
---

The projection matrix $H_{\mathrm{des}} = X(X^\top X)^{-1}X^\top$ onto the columns of the design matrix $X$ of the mismatched regression satisfies a restricted eigenvalue condition: there is a constant $\rho_{\mathrm{n}} = O(d\log(n)/n)$, with the side condition $\rho\,\rho_{\mathrm{n}} \leq \delta^2/(90U^2)$, such that $\lVert H_{\mathrm{des}} u \rVert^2 \leq \rho_{\mathrm{n}} \lVert u \rVert^2$ for every vector $u$ with at most $4$ non-zero entries, and $\lVert H_{\mathrm{des}} u \rVert^2 \leq \rho\,\rho_{\mathrm{n}} \lVert u \rVert^2$ for every $u$ with at most $2\rho$ non-zero entries, where $\rho$ is the search width of the local search, $\delta$ the separation gap and $U$ the bound on the spread of the responses (Assumption 3.1(1)).

> [!notation]
> - $H_{\mathrm{des}}$ — the projection matrix onto the columns of the design matrix, $H_{\mathrm{des}} = X(X^\top X)^{-1}X^\top$; the source writes it `H`.
> - $\rho_{\mathrm{n}}$ — the restricted eigenvalue constant: $O(d\log(n)/n)$, with $d$ the dimension and $n$ the sample size.
> - $\rho$ — the search width: the bound on the number of mismatches that the local search assumes. The source writes it `R`.
> - $u$ — a sparse vector of the restricted eigenvalue condition.
> - $r$ — the number of mismatched pairs: the count of records whose response is moved by the permutation.
> - $\delta$ — the separation gap of Assumption 3.1(1): the response of a mismatched record differs from its original by at least $\delta$. The source writes it `L`.
> - $U$ — a bound on the spread of the responses: $\max_{i,j}|y_i - y_j| \leq U$.

```quote
Assumption 3.1 (3) is a restricted eigenvalue (RE)-type condition [25] stating that: a multiplication of any $(2R)$-sparse vector by $\boldsymbol{H}$ will result in a vector with small norm (in the case $R\rho_{n}<1$).
```

## Remarks

- This is a restricted eigenvalue condition: multiplying a sparse vector by the design matrix produces a vector of small norm. The source says it allows the objective of the local search to be approximated by an easier one (Section 3.1).
- With $\rho_{\mathrm{n}} = \Theta(d\log(n)/n)$, the condition that the search width times $\rho_{\mathrm{n}}$ is at most the squared separation gap over the squared spread bound requires $n/\log(n) = \Omega(dr)$; the stronger condition $\rho^2\rho_{\mathrm{n}} \leq 1/10$ of Assumption 3.4(1) requires $n/\log(n) = \Omega(dr^2)$, with $r$ the number of mismatched pairs (Section 3.1).
- Section 3.3 of the source gives conditions on the distribution of the rows of the design matrix under which the assumption holds with high probability.