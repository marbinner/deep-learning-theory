---
type: result
summary: On two input shapes the predicted times can be accurate even where the measured second neuron repeats a vertex that the forecast already covered.
rigor: empirical
experiment: neuron-deformed-tetrahedron
assumes: ["[[Centered tetrahedral inputs with positive labels]]", "[[Fixed finite width]]", "[[Independent Gaussian weights with a common scale]]", "[[Two-layer network with an output scale]]", "[[Squared loss]]", "[[Gradient flow (definition)]]"]
quantity: ["[[Residual growth on a deformed tetrahedron]]"]
uses: ["[[Residual growth on a deformed tetrahedron]]"]
architectures: ["[[Multilayer perceptron]]"]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-14"
about: ["[[Neuron alignment and condensation]]"]
review: draft
---

Compare the same four unequal labels on two [[Centered tetrahedral inputs with positive labels|centered tetrahedra]]. Predict all four drops from the initial weights with the [[Residual growth on a deformed tetrahedron|residual growth calculation]]. At width 12 and initialization scale $0.05$ the following hold in the specified simulations.

- For seeds 605 through 608, all eight runs match the four predicted neurons and vertices in order. The root mean squared relative error over the 24 times of drops two through four is at most $0.018$. Using the unit-label switches after the same initial calculation gives error at least $0.04$.
- Three pairs have the same first vertex and both residual snapshots available. The greatest absolute change in any component between the paired snapshots is at most $0.0005$.
- For seed 633 on both shapes the observed first peak agrees with the forecast, then the second observed neuron peaks at that same vertex while the forecast selects a new one. All eight absolute relative time errors are at most $0.01$.

These are selected reproducible cases, including a failure found in a wider sweep. They give no estimate of the probability of success over random starts.

## Method

Take the sign triples $(1,1,1),(1,-1,-1),(-1,1,-1),(-1,-1,1)$ divided by $\sqrt3$ in that order and compare them with their images under

$$\begin{pmatrix}1.07&0.04&0\\0&0.96&-0.03\\0&0&0.98\end{pmatrix}.$$

Both use labels $(1.09,0.93,1.04,0.94)$. Draw independent standard normal weights, output first, once per seed and share them across shapes. Multiply by $\varepsilon=0.05$ for full training. Use a bias-free sum of $a_j\varphi(w_j^\top x)$ with $\varphi(z)=z^2\tanh z$, both layers trained by gradient flow on half mean squared loss.

Run classical fourth-order Runge–Kutta. Let $A$ be the maximum input norm and $Z_j=A\lVert w_j\rVert$. Divide $0.6$ by the maximum of

$$\max_j A Z_j^2,\quad\max_j A^2|a_j| Z_j,\quad
\frac14\sum_j\left(\varphi(Z_j)^2+(A a_j\varphi'(Z_j))^2\right)$$

to obtain the physical time step. Bisect each first crossing of $0.46,0.33,0.19,0.06$ for 28 iterations and restart at the upper endpoint. Exclude neurons selected at earlier measured crossings. Among the others choose the largest Euclidean norm of the four individual predictions and its largest signed prediction's vertex. Record the residual $0.08$ scaled time units after the first crossing if still before the second, shortening the step to land there. Stop after the fourth crossing or at $\varepsilon^2t=12$.

Run the forecast separately on the unscaled weights by the same integration scheme with scaled step $0.04/\lVert q\rVert^2$ for each neuron. Approximate divergence by first reaching norm 1024, select the largest signed prediction's vertex, and advance each survivor to that time. Use 52 bisections on the assigned prediction and 50 on each ratio in the first switch, starting the ratio between zero and $\sqrt{(y_j-\beta)/y_i}$. The control uses the same inputs and initial field, then residual $7/61$ on the first peak and $63/61$ elsewhere. From the next switch onward it uses zero on covered vertices and one elsewhere. Each relative error is forecast time divided by measured time minus one, using absolute times from initialization.

> [!notation]
> - $\varepsilon$ — common initialization scale.
> - $a_j$, $z$ — output weight and activation argument.
> - $q$ — rescaled neuron in the forecast.
> - $A$, $Z_j$ — largest input norm and resulting projection magnitude bound.

## Remarks

A repeated vertex here means that another neuron has its largest signed contribution there when the loss crosses the chosen level. The experiment does not identify which neuron caused the drop. The [[Successive loss drops on a deformed tetrahedron follow the residuals|deformation theorem]] is a limit under direction and neighborhood hypotheses. These numerical inputs have no certified inclusion in that neighborhood.
