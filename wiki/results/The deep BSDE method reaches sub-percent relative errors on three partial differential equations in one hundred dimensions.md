---
type: result
summary: On three semilinear or Hamilton-Jacobi-Bellman type PDEs in one hundred dimensions, the deep BSDE method reaches a relative error below one half of one percent at one point of the solution, in runtimes of minutes to half an hour.
rigor: empirical
provenance: published
source: "[[han2018solving]]"
locator: "Examples section, Figures 1-3; Materials and Methods, Effect of Number of Hidden Layers, Table 1"
about: ["[[Approximation of solutions of partial differential equations]]"]
unreported: [data, target, initialization, objective, algorithm, regime]
review: draft
---

The deep BSDE method of [[A semilinear parabolic PDE has a backward stochastic differential representation]], implemented as its Methodology section describes, was run on three partial differential equations in one hundred dimensions, each at one point of its solution, and each reported as a relative error of the computed value against a reference value:

- the nonlinear Black–Scholes equation with default risk on one hundred underlying assets, with terminal condition $\psi(x) = \min\{x_1, \dots, x_{100}\}$ and forty equidistant time steps: relative error $0.46\%$ in a runtime of $1607$ seconds, against the reference value $57.300$ computed by the multilevel Picard method;
- a linear-quadratic-Gaussian Hamilton–Jacobi–Bellman equation with terminal condition $\psi(x) = \log((1 + \lVert x\rVert^2)/2)$, control strength $\gamma = 1$ and twenty equidistant time steps: relative error $0.17\%$ in a runtime of $330$ seconds, against the exact solution given by the explicit formula;
- the Allen–Cahn equation with initial condition $\psi(x) = 1/(2 + 0.4\,\lVert x\rVert^2)$ and twenty equidistant time steps: relative error $0.30\%$ in a runtime of $647$ seconds, against the reference value $0.0528$ computed by the branching diffusion method.

Each figure is the mean and standard deviation of five independent runs with different random seeds, on a Macbook Pro with a 2.9 GHz Intel Core i5 processor and 16 GB of memory. In a further example, a one hundred dimensional reaction-diffusion equation with an explicit oscillating solution, the mean relative error fell from $2.29\%$ to $0.53\%$ as the number of hidden layers per sub-network grew from $0$ to $4$ (Table 1).

```quote
$u(t{=}0.3,x{=}(0,\dots,0))\approx 0.0528$. For this $100$-dimensional example PDE, the deep BSDE method achieves a relative error of $0.30\%$ in a runtime of $647$ seconds on a Macbook Pro.
```

> [!notation]
> - $\psi$ — the terminal or initial condition of each equation, a known function of the one hundred dimensional state; the source writes `g`.
> - $\gamma$ — the control strength of the linear-quadratic-Gaussian Hamilton–Jacobi–Bellman equation; the source writes `\lambda`.

## Method

The source reports the examples in its Examples section and in Materials and Methods. Each sub-network is fully connected with four layers: one input layer of dimension $d = 100$, two hidden layers of dimension $d + 10$, and one output layer of dimension $d$, with the rectifier as activation and batch normalization after each linear transformation; all parameters are initialized from a normal or a uniform distribution without pre-training. The loss is the expected squared difference between the terminal condition and the output of the stacked network, optimized with the Adam optimizer at the default hyper-parameters and a batch size of $64$. The relative errors are the relative $L^1$-approximation errors of five independent runs.

## Remarks

- The source reports means and standard deviations over five independent runs; the reference values of the first and third examples are themselves computed by other stochastic methods, so the errors are against approximations. For the second example the paper compares its value at $t=0$ with classical Monte Carlo of the explicit formula (14).
- The examples are one point in space and one time each. The method is described for a whole region at $t = 0$ with two extra networks, but no example reports an error on a region.
- The three equations are three of the equations the source treats as examples of its class: a nonlinear Black–Scholes equation, a Hamilton–Jacobi–Bellman equation of a linear-quadratic-Gaussian control problem, and a reaction-diffusion equation. Nothing is reported for a general semilinear parabolic equation, for a degenerate diffusion, or for a non-smooth terminal condition.
- The runtime is for one run on one laptop; the source does not report the number of gradient steps or the total training time beyond the runtime of each example.
- The source writes the terminal condition `g` and the control strength `\lambda`; here the terminal condition is $\psi$ and the control strength is $\gamma$, because the source's letters carry one meaning each elsewhere in the wiki: `g` is the diffusion coefficient of the stochastic formulas and `\lambda` the penalty strength of a regularizer.