---
type: result
summary: "In simulations of one neuron learning another on two input laws with dependent coordinates, the overlaps deviate from the closed equation by about 1.2 over the root of the dimension, and a start on two coordinates does not follow it."
rigor: empirical
provenance: original
author: "Claude Opus 5.6"
date: "2026-12-22"
experiment: dependent-inputs-closure
assumes: ["[[Sign-symmetric inputs whose squared coordinates have contrasts of bounded variance]]", "[[Loss gradient in the input projections bounded with five bounded derivatives]]", "[[Labels from a single-neuron teacher]]", "[[One-pass SGD]]", "[[Learning rate of order one over the input dimension]]", "[[A number of online steps of order one over the learning rate]]", "[[Squared loss]]"]
supports: ["[[Online SGD on sign-symmetric inputs with dependent coordinates keeps its overlaps near the solution of a closed equation]]"]
quantity: ["[[Order parameters of a teacher-student model]]"]
about: ["[[Closure of training on a small state]]", "[[Effective dynamics of summary statistics]]", "[[Online learning dynamics in teacher-student models]]"]
frameworks: ["[[Gaussian equivalence]]"]
models: ["[[Teacher-student setup]]"]
review: draft
---

A neuron $\tanh(w^\top x)$ learns the neuron $\tanh(w^{\star\top}x)$ by [[One-pass SGD|one-pass SGD]] on half the squared error, with the learning rate $1/d$ and for $6d$ steps. All entries of $w^\star$ are $1/\sqrt d$. The start $w$ has the entries $\pm1/\sqrt d$ with alternating signs. The distance is the largest difference on the way between the overlaps $\lVert w\rVert^2$, $w^\top w^\star$ and their [[Online SGD on sign-symmetric inputs with dependent coordinates keeps its overlaps near the solution of a closed equation|closed equation]], averaged over runs. In this simulation:

1. **Uniform inputs in the ball of the $\ell_1$ norm** follow the equation for Gaussian inputs. The distance times $\sqrt d$ is 1.17, 1.19 and 1.15 for $d=64$, $256$ and $1024$.
2. **Random signs with a random common size**, whose square is $0.4$ or $1.6$ with equal probability, follow the equation with this law of the length. The distance times $\sqrt d$ is 1.29, 1.33 and 1.25.
3. **The same inputs do not follow the Gaussian equation.** For $d=1024$ the distance from the Gaussian equation is 0.073, against 0.039 from the equation with the right law of the length. The two equations are 0.063 apart where they differ most, and this does not depend on $d$.
4. **A start on two coordinates does not follow the equation.** With independent random signs as inputs, $w=(\sqrt2,-\sqrt2,0,\dots,0)$ and the same $w^\star$, the distance from the Gaussian equation is 0.79, 0.79 and 0.78 for $d=256$, $1024$ and $4096$.

> [!notation]
> - $w^\star$ — the weights of the neuron that gives the labels.

## Method

The experiment `dependent-inputs-closure` runs with the checks of this repository. The distance is the root of the summed squares of the entries of the difference between the two overlap matrices, compared 16 times in each unit of time. It is averaged over 400 runs for $d=64$, 200 for $256$ and 30 for $1024$, and over 4 runs for $d=4096$, which only the last item uses. The runs differ much: the standard deviation of the distance between runs is about half its mean. A point in the ball is drawn as a vector of independent exponential variables with random signs, divided by their sum with one more, and scaled so that each coordinate has variance one. The closed equation is integrated by the fourth-order Runge–Kutta method with 180 steps, and its Gaussian means are sums over a grid of 41 by 41 points. Tests of the repository compare the covariance of the inputs with the identity, and the velocity of the equation with the average change in many single steps on Gaussian inputs.

## Remarks

- **Which part of the theorem it measures.** The first two items show the rate $d^{-1/2}$ for spread-out weights. The sum $\Xi$ of the theorem, which is $4/d$ at the start, stays below $10/d$ in all these runs. The experiment does not vary how spread out the start is between the two extremes, and it does not go to times that grow with $d$.
- **Why the fourth item is no contradiction.** There $\Xi_0$ is above 8 for every $d$, so the bound says nothing. The student sees its input through two signs only, and its projection takes the three values $0$ and $\pm2\sqrt2$. A Gaussian variable with the same variance is a bad picture of it.
- **Limits.** One trained vector, one activation, two input laws, one learning rate.
