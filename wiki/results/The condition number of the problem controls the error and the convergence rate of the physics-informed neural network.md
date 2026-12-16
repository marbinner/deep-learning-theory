---
type: result
summary: "For a well-posed boundary value problem whose inverse operator is Lipschitz, the relative error of the physics-informed neural network is controlled by the condition number of the problem times the square root of the loss."
rigor: proved
kind: theorem
provenance: published
source: "[[liu2024preconditioning]]"
locator: "Corollary 3.6 and Theorem 3.9"
assumes: ["[[The inverse operator of the boundary value problem is locally Lipschitz]]", "[[The neural network has sufficient approximation capability for the boundary value problem]]"]
uses: ["[[The relative condition number of a boundary value problem solved by a physics-informed neural network]]", "[[Average convergence rate of a kernel matrix]]"]
independent-of: [data, initialization, algorithm]
architectures: ["[[Physics-informed neural networks]]"]
review: draft
---

Consider a boundary value problem $\mathcal{P}$ with the differential operator $\mathcal{G}$, the exact solution $u$ and the data $\nu$, solved by a physics-informed neural network with the loss $\mathcal{L}(\theta) = \lVert \delta \nu \rVert^2$ of the residual, under the conditions that the inverse operator $\mathcal{G}^{-1}$ is well defined and Fréchet differentiable and that the [[The neural network has sufficient approximation capability for the boundary value problem]] holds. Let $\mathrm{cond}(\mathcal{P})$ be the [[The relative condition number of a boundary value problem solved by a physics-informed neural network|relative condition number]] of the problem. Then, if $\mathrm{cond}(\mathcal{P}) < \infty$, there is a function $\alpha$ with $\lim_{x \to 0^+} \alpha(x) = 0$ such that for any parameters $\theta$ with $\sqrt{\mathcal{L}(\theta)} \le \varepsilon$,

$$\frac{\lVert u_\theta - u \rVert}{\lVert u \rVert} \le \left( \mathrm{cond}(\mathcal{P}) + \alpha(\varepsilon) \right) \frac{\sqrt{\mathcal{L}(\theta)}}{\lVert \nu \rVert} ,$$

so the condition number is the factor that scales the loss into the prediction error. And under the assumptions of the [[neural tangent kernel]] theory the source invokes, the [[Average convergence rate of a kernel matrix|average convergence rate]] $c(t)$ of the kernel at time $t$ satisfies

$$c(t) \gtrsim \frac{\lVert \nu \rVert^2 / (\lVert u \rVert^2 \lvert \mathrm{dom} \rvert)}{\mathrm{cond}(\mathcal{P})^2 + \alpha(\mathcal{L}(\theta_t))} \, \left\lVert \frac{\partial u_{\theta_t}}{\partial \theta} \right\rVert^2 ,$$

so a smaller condition number gives a faster average convergence: the source reads its Theorem 3.9 as saying that a small condition number could greatly accelerate the convergence.

```quote
Corollary 3.6 (Error Control). Assuming that $\mathrm{cond}(\mathcal{P})<\infty$, there exists a function $\alpha\colon(0,\xi)\rightarrow\mathbb{R},\xi>0$ with $\lim_{x\to 0^{+}}\alpha(x)=0$, such that for any $\epsilon\in(0,\xi),\bm{\theta}\in\Theta\land\sqrt{\mathcal{L}(\bm{\theta})}\leq\epsilon$, it holds that: [...] Theorem 3.9 (Convergence Rate). Let $U$ be a set such that $\{u_{\bm{\theta}(t)}\mid t\in[0,+\infty)\}\subset U$. Suppose that $\mathcal{F}^{-1}$ is well-defined and Fréchet differentiable in $\mathcal{F}(U)$. Under the assumption that $\mathrm{cond}(\mathcal{P})<\infty$ and other assumptions in the NTK (Jacot et al., 2018; Wang et al., 2022c), the average convergence rate $c(t)$ at time $t$ satisfies that: [...]
```

> [!notation]
> - $\mathcal{P}$ — the boundary value problem the network solves, as the source denotes it.
> - $\mathcal{G}$ — the differential operator of the problem, applied to the network's output; the source writes it `\mathcal{F}`, which this wiki reserves for the function class.
> - $\mathrm{cond}(\mathcal{P})$ — the relative condition number of the problem, as [[The relative condition number of a boundary value problem solved by a physics-informed neural network]] defines it.
> - $\nu$ — the data of the problem, the right-hand side of the equation; the source writes it `f`, which this wiki reserves for the output of the model.
> - $u_\theta$ — the network's output at the parameters $\theta$, the approximation of $u$.
> - $\varepsilon$ — the threshold of the loss under which the error control holds; the source writes it `\epsilon`, which this wiki writes `\varepsilon`.
> - $\lvert \mathrm{dom} \rvert$ — the measure of the domain of the problem; the source writes it `|\Omega|`, which this wiki reserves for an order of growth.
> - $\alpha$ — a function that tends to zero with its argument, as the source states it; a different $\alpha$ in each of the two statements, as in the source.

## Proof

In the source: Corollary 3.6 from Definition 3.1 directly (its Appendix A.4); Theorem 3.9 in Appendix A.5, from the spectral decomposition of the kernel of the gradient flow and the bound on the average convergence rate below.

## Remarks

- The two statements hold under different sets of conditions: the error control needs only the definition of the condition number and the finiteness of $\mathrm{cond}(\mathcal{P})$, while the convergence rate adds the assumptions of the [[neural tangent kernel]] theory the source cites (Jacot et al. 2018; Wang et al. 2022), which the infinite-width setting of [[The neural tangent kernel of a physics-informed neural network stays constant during training in the infinite-width limit]] supplies.
- The condition number is a property of the problem and not of the algorithm: the source's Remark 3.4 says that $\mathsf{L}$, the Lipschitz constant of the inverse operator, "fundamentally depends on the intrinsic nature of the problem and it is independent of the specific algorithm", so algorithmic changes may not mitigate the pathology unless the problem is reformulated.
- The source proves the theorems for well-posed linear boundary value problems and estimates the condition number of three further problems numerically (its Section 5.2); its preconditioning algorithm computes a matrix that transforms the discretized system, and its experiments on 18 problems report that the method reduces the error by about an order of magnitude in 7 of them.