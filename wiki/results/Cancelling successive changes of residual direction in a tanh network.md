---
type: result
summary: "A Vandermonde system gives starts near a stationary point for which the first change of residual direction occurs exactly at order twice the number of adjustable groups plus one."
kind: theorem
rigor: proved
assumes: ["[[A fully connected tanh network with zero output weights]]", "[[Two nonorthogonal examples with opposite labels and an orthogonal test input]]", "[[Groups of tanh units near a stationary start]]", "[[Squared loss]]", "[[Gradient flow (definition)]]"]
independent-of: [regime]
models: ["[[Two-layer network]]"]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-15"
about: ["[[Predicting the learned function from early training]]", "[[Two-layer network]]"]
review: draft
---

Take [[Groups of tanh units near a stationary start]] in [[A fully connected tanh network with zero output weights]] on [[Two nonorthogonal examples with opposite labels and an orthogonal test input]]. Use [[Gradient flow (definition)|gradient flow]] on half the mean [[Squared loss|squared error]]. The mean prediction with the residual held fixed is $E_{\rm f}$ in [[When a hidden weight first affects the output on two examples]]. Put

$$\mu_j=1-\beta_j^2,\qquad z_j=\mu_j^2,\qquad
M_i(\omega)=E_{\rm f}^{(2i+1)}(0)\quad(0\le i\le k),$$

with derivatives in time $s=t/m$. For each choice of fractions and distinct means there is a sufficiently small radius $\zeta$ for which the following hold.

1. Initial derivatives through order $2k+2$ on every input determine the entire output trajectory.
2. One can choose the $k$ half-differences $\omega_1,\ldots,\omega_k$ analytically in $\omega_0=\delta$ near zero, all vanishing at zero, so that $M_0=\cdots=M_{k-1}=0,\qquad
   M_k=r_0\beta_0\delta\prod_{j=1}^k(z_0-z_j)+O(\delta^2)$. For small nonzero $\delta$ the training residual first changes direction at order $2k+1$. Changing the third coordinates of group $\star$ does not change any output derivative through that order, on any input. Its output weight first changes at order $2k+2$.

These conclusions alone give no lower bound on a test gap at convergence.

> [!notation]
> - $\mu_j$, $z_j$, $M_i$, $\delta$ — derivative of the activation at zero half-difference, its square, odd derivatives of the auxiliary mean and first group's half-difference.
> - $E_{\rm f}$, $s$ — mean prediction in the auxiliary system and rescaled time.

## Proof

Consider the path with fixed residual in [[When a hidden weight first affects the output on two examples]]. For the mean and half-difference of activations in one group, it gives

$$a'=h,\qquad g'=\tfrac54 a ZC,\qquad h'=a(Z^2+C^2/4),
\qquad Z=1-g^2-h^2,\quad C=-2gh.$$

Each $M_i$ is analytic in the initial conditions, in fact polynomial in $\beta,\omega$. Linearize at $g=\beta_j$, $h=a=0$. To first order the perturbation of $g$ stays zero, $a'=h$ and $h'=\mu_j^2 a$. With initial half-difference $\omega_j$ the linear part of $a$ is $\omega_j\sinh(\mu_j s)/\mu_j$. Therefore

$$\partial_{\omega_j}M_i(0)=r_j\beta_j z_j^i\qquad(0\le i,j\le k).$$

This matrix is Vandermonde with nonzero column factors. By invertibility the only simultaneous zero of the $k+1$ functions in a sufficiently small neighbourhood is $\omega=0$. At that point all predictions stay zero. At every other start the first nonzero mean derivative is odd and at most $2k+1$. It is also the first nonzero derivative of the actual mean. The initial velocity distinguishes the stationary case from the others by the ridge independence in the preceding result. In every nonstationary case its recovery argument applies at the next order. This proves the first assertion.

Now take the rows $0,\ldots,k-1$ and columns $1,\ldots,k$. This square submatrix is again invertible. The analytic implicit function theorem gives the functions of $\delta$ in the second assertion. Write

$$c_j=r_j\beta_j\left.\frac{\mathrm{d}\omega_j}{\mathrm{d}\delta}\right|_{\delta=0}.$$

Along this curve $c_0=r_0\beta_0$ and

$$\sum_{j=0}^k c_j z_j^i=0\quad(0\le i< k).$$

To evaluate the derivative of $M_k$, subtract from $z^k$ the monic product $\prod_{i=1}^k(z-z_i)$. The remainder has degree below $k$, hence its weighted sum is zero. The product contributes only at $z_0$. This gives the expansion, with nonzero linear coefficient. The auxiliary mean is odd, so the preceding result gives all claims about the true flow, since the residual half-difference starts at one. ∎

> [!notation]
> - $g$, $h$, $Z$, $C$ — mean and half-difference of activations and of their derivatives in preactivation.
> - $c_j$ — weighted derivative of an initial half-difference on the cancelling curve.

## Remarks

These are exact equations. Vanishing of the first-order terms in the starting perturbation would on its own leave higher powers of that perturbation in the derivatives that must match. The implicit function theorem removes those terms as well.
