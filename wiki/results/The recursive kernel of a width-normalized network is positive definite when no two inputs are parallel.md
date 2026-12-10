---
type: result
summary: If the activation is analytic and not a polynomial and no two training inputs are parallel, the recursive kernel of the last hidden layer is strictly positive definite on the training inputs.
rigor: proved
kind: proposition
provenance: published
source: "[[du2019gradient]]"
locator: "Proposition F.1"
architectures: ["[[Multilayer perceptron]]"]
assumes: ["[[Fully connected network with a width-normalized activation]]", "[[Analytic activation that is not a polynomial]]", "[[No two training inputs are parallel]]"]
independent-of: [target, initialization, objective, algorithm, regime]
review: draft
---

Let the activation $\varphi$ be [[Analytic activation that is not a polynomial|analytic and not a polynomial]], and let no two of the training inputs be parallel. For a [[Fully connected network with a width-normalized activation|width-normalized network]] of any depth, let $K^{(L-1)}(X, X)$ be the matrix of the [[Recursive kernel of a width-normalized network|recursive kernel]] of its last hidden layer on the training inputs. Then

$$\lambda_{\min}\bigl(K^{(L-1)}(X, X)\bigr) > 0.$$

The smallest eigenvalue that sets the convergence rate of [[Gradient descent on a deep fully connected network reaches zero training loss at a linear rate]] is therefore positive under exactly these conditions.

```quote
Assume $\sigma(\cdot)$ satisfies Condition 3.2 and for any $i,j\in[n],i\neq j$, $\mathbf{x}_{i}\not\parallel\mathbf{x}_{j}$.
Then we have $\lambda_{\min}\left(\mathbf{K}^{(H)}\right)>0$ where $\lambda_{\min}\left(\mathbf{K}^{(H)}\right)$ is defined in Equation (7).
```

## Proof

The source proves it in Appendix F.1 by induction on the layer. The induction rests on Lemma F.1: for inputs no two of which are parallel, the matrix with entries

$$\mathbb{E}_{w \sim \mathcal{N}(0, I)}\bigl[\varphi(w^\top x_i)\,\varphi(w^\top x_j)\bigr]$$

is strictly positive definite, because the feature maps $\varphi(w^\top x_i)\, x_i$ are linearly independent functions of $w$. If a linear combination of them vanished, differentiating it $n-2$ times, as the source does, would give $\sum_i a_i\, \varphi^{(n-1)}(w^\top x_i)\, x_i^{\otimes (n-1)} = 0$; the tensor powers $x_i^{\otimes(n-1)}$ are linearly independent for non-parallel inputs, so $a_i\, \varphi^{(n-1)}(w^\top x_i) = 0$ for every $i$. Since $\varphi$ is not a polynomial, $\varphi^{(n-1)}$ is not identically zero, and one $w$ can avoid the finitely many hyperplanes on which it vanishes, so every $a_i = 0$. Lemma F.2 gives the same conclusion for the derivative $\varphi'$ in place of $\varphi$, which is the factor that enters the kernel of the last hidden layer. Applying the two lemmas layer by layer gives the statement.

## Remarks

- The condition enters only through the strict positive definiteness of the kernel. It is not needed for the rate once $\lambda_0 > 0$ is known.
- The source states the proposition for the matrix it calls `K^{(H)}`, which is $K^{(L-1)}$ here.
- The statement is about the kernel, not about a trained network: it holds whatever the initialization, the loss, the algorithm and the number of samples.
