---
type: result
summary: "On two inputs an initially silent tanh unit first contributes one derivative after the mean prediction becomes nonzero along a path with the residual held fixed."
kind: theorem
rigor: proved
assumes: ["[[A fully connected tanh network with zero output weights]]", "[[Two nonorthogonal examples with opposite labels and an orthogonal test input]]", "[[Squared loss]]", "[[Gradient flow (definition)]]"]
independent-of: [regime]
models: ["[[Two-layer network]]"]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-15"
about: ["[[Predicting the learned function from early training]]", "[[Two-layer network]]"]
review: draft
---

Use [[A fully connected tanh network with zero output weights]] on [[Two nonorthogonal examples with opposite labels and an orthogonal test input]]. Apply [[Gradient flow (definition)|gradient flow]] to half the **mean** [[Squared loss|squared error]]. Set $s=t/m$. For one unit write

$$\xi=w^{(1)}/2,\qquad \nu=w^{(2)},\qquad
g\pm h=\tanh(\xi\pm\nu),\qquad
Z=1-g^2-h^2,\quad C=-2gh.$$

Thus $g$ is the mean activation on the two inputs and $h$ the half-difference. Write

$$E=\frac1m\sum_j a_j g_j,\qquad P=\frac1m\sum_j a_j h_j,\qquad \rho=1-P.$$

In these coordinates the residual has mean $-E$ and half-difference $\rho$. A prime denotes differentiation in $s$. The equations for each unit are

$$a'=-gE+h\rho,\qquad \xi'=\tfrac14 a(-ZE+C\rho),\qquad
\nu'=a(-CE+Z\rho).$$

The third coordinate is constant. Define an auxiliary path by **replacing $E,\rho$ on the right by $0,1$** and using the same start. Denote its predicted mean and half-difference by $E_{\rm f},P_{\rm f}$.

The initial time derivative of the output as a function on all inputs determines the multiset of initial vectors with $h(0)\ne0$. Call the other units silent at the start. The following alternatives hold.

- If $E_{\rm f}$ vanishes identically near zero, the silent units never move or contribute, and the first derivative already determines the whole output trajectory.
- Otherwise let $q$ be the first order with $E_{\rm f}^{(q)}(0)\ne0$. It is odd. The actual mean $E$ has the same first nonzero derivative, including its value in time $s$. In a silent unit the output weight has first nonzero derivative $a^{(q+1)}(0)=-g(0)E_{\rm f}^{(q)}(0)$. With the other units fixed one can change the silent third coordinates without changing the output derivatives on **any** input through order $q$. Derivatives through order $q+1$ on every input determine the entire initial multiset.

> [!notation]
> - $s$, $\xi$, $\nu$, $g$, $h$ — rescaled time, half the first hidden coordinate, second coordinate, mean and half-difference of the two activations.
> - $Z$, $C$, $E$, $P$, $\rho$ — mean and half-difference of the two activation derivatives with respect to preactivation, mean and half-difference of predictions, and half-difference of residuals.
> - $q$ — order of the first nonzero mean derivative with fixed driving residual (subscript f on the predictions).

## Proof

The loss is $(E^2+\rho^2)/2$. Differentiate it, using $\partial_\xi g=\partial_\nu h=Z$ and $\partial_\nu g=\partial_\xi h=C$. The factor $1/4$ comes from the two changes of scale between $\xi$ and the first coordinate. All paths are analytic at finite times. They exist globally forward since the actual loss is nonincreasing, the output-weight velocities are bounded on both paths and hidden velocities are bounded by a constant times the magnitudes of the output weights.

For the initial prediction derivative in $s$ one obtains

$$\left.\frac{\mathrm{d}}{\mathrm{d}s} f_{ms}(x)\right|_{s=0}
=\frac1m\sum_j h_j(0)\tanh(u_j^\top x).$$

The ridge functions for distinct initial vectors are linearly independent by the line restriction argument in [[A single training example and the initial velocity of a tanh network]]. The coefficient per copy is known from its vector, so all multiplicities with nonzero coefficient are fixed. At a silent unit $\nu(0)=0$ by strict monotonicity, hence $g(0)>0$ by the first-coordinate convention. A silent unit stays fixed on the auxiliary path. The two curves $E_{\rm f},P_{\rm f}$ can be computed using just the units recovered from the velocity and the known width.

The auxiliary equations are invariant under time reversal with a simultaneous sign change of the output weights. Thus both predictions are odd. Reparametrize the auxiliary path by the solution of

$$\tau'=1-P_{\rm f}(\tau),\qquad \tau(0)=0.$$

Near zero $\tau=s+O(s^2)$. The reparametrized path solves the actual system except for the missing terms proportional to $E_{\rm f}(\tau)$. If this vanishes identically, the paths agree locally by uniqueness. The silent units stay fixed for all times by analyticity, and the active trajectory determines all predictions.

Otherwise the missing terms are $O(s^q)$. On a compact neighbourhood of the start the field is Lipschitz. Integrating the error with the Lipschitz bound gives a path difference $O(s^{q+1})$. In particular $E$ has the stated derivative. Each silent unit has $a=O(s^{q+1})$, so its hidden coordinates move by $O(s^{q+2})$. Substitution in $a'$ gives the formula and the absence of any earlier contribution.

For two starts agreeing through order $q+1$, the nonsilent units agree initially and see the same residual derivatives through order $q$ by evaluating at the training inputs. Successive differentiation therefore gives identical contributions from them through order $q+1$. Subtracting those terms leaves precisely the sum of the silent ridges with the displayed nonzero coefficients divided by $m$. The same linear independence recovers each remaining multiplicity. ∎

> [!notation]
> - $\tau$ — time along the path with fixed driving residual.

## Remarks

If the hidden vectors have a joint density, almost surely no unit has second coordinate zero. One time derivative then determines the whole trajectory for that start. A uniform claim over all starts has to address the exceptional set.
