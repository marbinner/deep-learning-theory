---
type: result
summary: The cosine construction solves every modular task whose target is u(r)+v(s) modulo P, and, when F is invertible, every task whose target is F applied to that sum.
rigor: heuristic
provenance: published
source: "[[gromov2023grokking]]"
locator: "Claim II and Corollary, Section 3.2"
assumes: ["[[Modular arithmetic task (definition)]]", "[[Two-layer quadratic network (definition)]]", "[[Wide hidden layers]]"]
independent-of: [algorithm, initialization, objective]
models: ["[[Modular arithmetic tasks]]"]
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

Let the model and the task be those of [[Analytic weights solve modular addition in a two-layer quadratic network]]: a [[Two-layer quadratic network (definition)|two-layer quadratic network]] of width $m$ on the [[Modular arithmetic task (definition)]] with modulus $P$. Let $u$ and $v$ be any functions of one residue, and let the target of the pair $(r, s)$ be

$$c = u(r) + v(s) \bmod P .$$

Keep the phases $\rho^{(1)}_k, \rho^{(2)}_k, \rho^{(3)}_k$ with $\rho^{(1)}_k + \rho^{(2)}_k = \rho^{(3)}_k$, and set the first-layer weight of unit $k$ on the coordinate of $r$ to $\cos(2\pi k u(r)/P + \rho^{(1)}_k)$, on the coordinate of $s$ to $\cos(2\pi k v(s)/P + \rho^{(2)}_k)$, and the second-layer weight on the output coordinate of $c$ to $\cos(-2\pi k c/P - \rho^{(3)}_k)$. Then the output at class $c$ approximates $\frac{1}{2}\delta(u(r)+v(s)-c \bmod P)$, and the approximation becomes exact as $m \to \infty$. The second-layer weights are the same as for addition; only the first layer changes with the task.

If instead the target is $F(u(r)+v(s)) \bmod P$ for an invertible $F$, the same first layer works and the second-layer weight of unit $k$ on the coordinate of $c$ becomes $\cos(-2\pi k F^{-1}(c)/P - \rho^{(3)}_k)$. When $F^{-1}$ has several branches, the accuracy is approximately one over the number of branches.

> [!notation]
> - $u$, $v$ — functions of one residue that determine the target, $c = u(r) + v(s) \bmod P$.
> - $F$ — an invertible function applied to the sum $u(r)+v(s)$.

```quote
Claim II. If the network function has the form (4) then the weights $W^{(1)}_{kn}$ and $W^{(2)}_{qk}$ solving the modular task $f(n,m)=f_{1}(n)+f_{2}(m)\,\,\textrm{mod}\,\,p$ are given by [...] and Eq. (7). The weights depend on the modular arithmetic task at hand. Furthermore, for this class of tasks the weights in the readout layer are unchanged. [...] Corollary. Given the Claim II, a more general modular task $\tilde{f}(n,m)=F(f_{1}(n)+f_{2}(m))\,\,\text{mod}\,\,p$, can be solved, assuming that $F$ is invertible. This is accomplished by modifying the readout layer weights as follows [...] Note that application of $F^{-1}$ must follow modular arithmetic rules. If $F^{-1}$ is not single-value then the accuracy will be approximately $100\%/b$, where $b$ is the number of branches.
```

## Derivation

The source observes that the derivation of [[Analytic weights solve modular addition in a two-layer quadratic network]] holds without change when $r$ is replaced by $u(r)$ and $s$ by $v(s)$: the sum-frequency term becomes $\cos(2\pi k (u(r)+v(s)-c)/P)$ and the phase constraint makes it interfere constructively at $c = u(r)+v(s) \bmod P$ (Section 3.2). The corollary replaces the frequency of the readout by the frequency of $F^{-1}(c)$, so that the delta function is supported on $u(r)+v(s) = F^{-1}(c)$; applying $F$ to both sides gives the target. If $F^{-1}$ has $b$ branches, only one of them is the true class and the rest receive the same logit, which gives the factor $1/b$.

## Remarks

- The source reports that the optimizer finds these weights for tasks of this class, and that it could not find an analytic solution for tasks that are the product of a function of each operand, although they can also be grokked; the source's example is $f(n,m)=nm$ (Appendix C).
- The source's example $f(n,m) = n^2+m^2$ has $u(r)=r^2$ and $v(s)=s^2$; its example $(n+m)^2$ has $F(c)=c^2$ with two branches, and the analytic solution then has accuracy about one half.
- The source says that with $F^{-1}$ multivalued the analytic solution's accuracy is about $100\%/b$; it states this for the construction, not for the trained network.
