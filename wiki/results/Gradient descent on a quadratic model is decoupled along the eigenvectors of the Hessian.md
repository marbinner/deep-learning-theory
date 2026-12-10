---
type: result
summary: On a quadratic objective, gradient descent separates into one independent one-dimensional quadratic per Hessian eigenvector, and each coordinate converges exactly when its eigenvalue lies between zero and two over the step size.
rigor: proved
kind: proposition
provenance: published
source: "[[cohen2021gradient]]"
locator: "Section 2 and Appendix B"
assumes: ["[[Quadratic model of training (definition)]]", "[[Gradient descent (definition)]]"]
independent-of: ["data", "target", "architecture", "initialization", "regime"]
models: ["[[Quadratic models of training]]"]
review: draft
---

Let the objective be the [[Quadratic model of training (definition)|quadratic model]] $\mathcal{L}(\theta)=\frac{1}{2}\theta^\top A\theta+r^\top\theta+c$, with $A$ symmetric and invertible, and let $(\alpha_j,v_j)$ be the eigenvalue–eigenvector pairs of $A$, with $v_j$ of unit norm. Run [[Gradient descent (definition)|gradient descent]] with a fixed step size $\eta>0$. Then for every $j$ the coordinate $u_{j,t}=v_j^\top\theta_t$ satisfies

$$u_{j,t+1}-u_j^\star=(1-\eta\alpha_j)\left(u_{j,t}-u_j^\star\right),$$

where $u_j^\star=-v_j^\top r/\alpha_j$ is the fixed point of that coordinate. Hence $u_{j,t}$ converges if and only if $|1-\eta\alpha_j|<1$, which for $\alpha_j>0$ is $0<\alpha_j<2/\eta$, and it diverges if $\alpha_j>2/\eta$ or $\alpha_j<0$.

```quote
To see why, consider first the one-dimensional quadratic [...] The update rule is $x_{t+1}=x_{t}-\eta(ax_{t}+b)$, which means that the error $x_{t}-x^{*}$ evolves as $(x_{t+1}-x^{*})=(1-\eta a)(x_{t}-x^{*})$. [...] Now consider the general $d$-dimensional case. [...] when the gradient descent iterates $\{\mathbf{x}_{t}\}$ are expressed in the special coordinate system whose axes are the eigenvectors of $\mathbf{A}$, each coordinate evolves separately.
```

> [!notation]
> - $\alpha_j$ — the eigenvalue of $A$ along the $j$-th eigenvector.
> - $v_j$ — the $j$-th eigenvector of $A$, of unit norm.
> - $u_{j,t}$ — the coordinate $v_j^\top\theta_t$ of the parameters at step $t$.
> - $u_j^\star$ — the fixed point of the coordinate $u_j$.

## Proof

In the source, Section 2 for the one-dimensional recursion and Appendix B for the coordinate decomposition. The coordinate update follows by multiplying the update $\theta_{t+1}=\theta_t-\eta(A\theta_t+r)$ by $v_j^\top$: since $Av_j=\alpha_jv_j$, it is $u_{j,t+1}=u_{j,t}-\eta(\alpha_ju_{j,t}+v_j^\top r)$. The fixed point solves $u_j^\star=(1-\eta\alpha_j)u_j^\star-\eta v_j^\top r$, that is $u_j^\star=-v_j^\top r/\alpha_j$, and subtracting it gives the recursion above.

## Remarks

- The source states the divergence half as its Proposition 1 in Appendix B, and this page states it separately as [[Gradient descent diverges on a quadratic above the stability threshold]].
- The threshold $2/\eta$ is the stability threshold of gradient descent on a quadratic. For a positive eigenvalue the coordinate converges while $0<\alpha_j<2/\eta$; a negative eigenvalue diverges at every step size, because $1-\eta\alpha_j>1$ ([[cohen2021gradient]], Section 2).
- The result is about the exact quadratic objective. The source uses it as the model of the second-order Taylor approximation of a network's loss at a point, and reports that the approximation tracks the real loss before the sharpness reaches $2/\eta$ and that the real dynamics departs from it at the edge of stability ([[cohen2021gradient]], Section 3.2).
