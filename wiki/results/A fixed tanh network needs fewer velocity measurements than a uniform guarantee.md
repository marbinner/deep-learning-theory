---
type: result
summary: "For any fixed start in a tanh model trained on one example, one more random velocity observation than the number of free initial coordinates is necessary and sufficient for almost-sure prediction."
kind: theorem
rigor: proved
assumes: ["[[A fully connected tanh network with zero output weights]]", "[[One training direction and an orthogonal test direction]]", "[[Exact initial velocities at independent Gaussian inputs]]", "[[Squared loss]]", "[[Gradient flow (definition)]]", "[[Infinite training time]]"]
models: ["[[Two-layer network]]"]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-15"
about: ["[[Predicting the learned function from early training]]", "[[Two-layer network]]"]
review: draft
---

Take [[A fully connected tanh network with zero output weights]] of width $m$ in dimension $d\ge2$, with [[One training direction and an orthogonal test direction]]. Run [[Gradient flow (definition)|gradient flow]] on half the [[Squared loss|squared error]] and predict at [[Infinite training time|convergence]]. Use [[Exact initial velocities at independent Gaussian inputs]].

Fix **any** admissible start $U$ before drawing the inputs. Write $D=md$, $F(U,x)$ for the initial velocity and $G(U)$ for the trained answer at $e_2$. For any $0\le\varepsilon\le 1/2$ the least $N$ for which, almost surely, every competitor $\tilde U$ satisfies

$$ F(U,z_i)=F(\tilde U,z_i)\quad(1\le i\le N)
\quad\Longrightarrow\quad |G(U)-G(\tilde U)|\le\varepsilon $$

is

$$\boxed{\qquad N=md+1.\qquad}$$

At this count the whole trajectory of output functions is determined almost surely. At $D$ there is positive probability of a test gap above $1/2$, even for a fixed start with repeated vectors.

There is a distinction between local and global prediction. If the fixed start has pairwise distinct vectors, then almost surely the $D$ measurements determine the start **locally**. With fewer than $D$ there are almost surely arbitrarily close competitors with exactly matching measurements and different test answers.

> [!notation]
> - $F$, $G$, $\varepsilon$, $\tilde U$ — initial velocity, trained test answer, allowed gap and competing start.

## Proof

By [[A single training example and the initial velocity of a tanh network]], $m^2 F(U,x)=\sum_j\tanh(u_j^{(1)})\tanh(u_j^\top x)$ and knowing the full velocity suffices. For the upper bound apply the analytic dimension argument in [[How many initial velocity measurements predict a trained tanh network]] to $F(U,x)-F(\tilde U,x)$ with only the $D$ coordinates of $\tilde U$ free. See also [[amir2023neural]] (Theorem A.2).

**A competitor for every fixed start.** Write $\gamma_j=u_j^{(1)}>0$. Choose $\beta>0$ so small that $\tanh \beta<\sum_j\tanh(\gamma_j)$. Use one competitor vector $\beta e_1+sM e_2$ and $m-1$ vectors $h_i e_1$, for a sign $s\in\{-1,1\}$, a large $M>0$ and distinct small positive $h_i$ different from all $\gamma_j$. Choose $s$ opposite to the sign of $G(U)$, using either sign if it is zero.

Take the $h_i$ small enough that

$$Y(v)=\frac{\sum_j\tanh(\gamma_j)\tanh(\gamma_j v)
-\sum_i\tanh(h_i)\tanh(h_i v)}{\tanh \beta}$$

satisfies $Y(+\infty)>1$. Also take them small enough that the exceptional vector's trained readout divided by $m$ exceeds $3/4$. This quantity is independent of $s,M$ and at zero small slopes is at least one by interpolation, with continuity as in the initial velocity result. Thus $G(\tilde U)$ has sign $s$ and magnitude above $1/2$ for all sufficiently large $M$.

**Finding $D$ matching locations.** Write the input as

$$x=(v,s\delta \psi,\xi),\qquad \delta=1/M,\quad \xi\in\mathbb{R}^{d-2}.$$

With these coordinates the exceptional activation is $\tanh(\beta v+\psi)$. The equation $m^2(F(U,x)-F(\tilde U,x))=0$ extends analytically to $\delta=0$. Its derivative in $\psi$ at the origin in $(v,\psi,\xi,\delta)$ is $-\tanh \beta\ne0$. Solve for $\psi$ analytically near that origin as a function of $(v,\xi,\delta)$. At $\delta=0$ and $\xi=0$ the solution is $\psi=\operatorname{arctanh}(Y(v))-\beta v$.

At these locations consider rows of the derivative of $m^2F(\tilde U,x)$ in the competitor, holding each input fixed when differentiating. Multiply the columns for second coordinates by $sM$. The resulting row extends to $\delta=0$. Indeed the block at vector $u$ with activation $r_u$ becomes

$$(1-\tanh^2(u^{(1)}))\,r_u e_1+
\tanh(u^{(1)})(1-r_u^2)(v,\psi,\xi).$$

In this expression $r_u$ is either $\tanh(h_i v)$ or $\tanh(\beta v+\psi)$.

At $\delta=0$ the rows span $\mathbb{R}^D$ even for $(v,\xi)$ in a small neighbourhood. To see this, suppose a linear relation holds. First put $\xi=0$. Exactly as in the independence argument for the uniform result, the relation takes the form

$$P_0(v)+vP_1(v)+\operatorname{arctanh}(Y(v))P_2(v)=0.$$

Here $P_0$ is a linear combination of the hyperbolic tangents at the distinct slopes among $\gamma_j,h_i$, grouping any repeats. Both $P_1$ and $P_2$ are combinations only of $1-\tanh^2(h_i v)$ and $1-Y(v)^2$. The logarithmic divergence at the first positive $v$ with $|Y(v)|=1$ forces $P_2=0$. The nonzero limit of $1-Y^2$ and the distinct exponential rates then eliminate all coefficients in $P_2$ and $P_1$ by the same argument, allowing zero coefficients at slopes absent from a sum. This kills all first- and second-coordinate coefficients. For each other coordinate, vary just that entry of $\xi$, divide by it and let it tend to zero. Independence of the same functions eliminates its coefficients too.

Choose $D$ points $(v,\xi)$ giving a nonsingular matrix there. For all sufficiently small positive $\delta$ use the corresponding solutions for $\psi$. The scaled matrix stays nonsingular by continuity. Undoing the column scaling, we now have finite inputs with identical velocities and invertible derivative in the competitor. The test gap exceeds $1/2$.

The implicit function theorem in the competitor coordinates yields matching competitors for an open neighbourhood of this input tuple, keeping $U$ fixed and the gap above $1/2$. This has positive Gaussian probability and gives the lower bound, including for smaller counts by discarding inputs.

> [!notation]
> - $\gamma_j$, $\beta$, $s$, $M$, $h_i$, $Y$ — first coordinates in the fixed start, first coordinate of the exceptional weight, sign and magnitude of its second coordinate, small slopes and activation on the limiting curve.
> - $v$, $\psi$, $\xi$, $\delta$ — first input coordinate, rescaled second coordinate, remaining coordinates and reciprocal scale.
> - $r_u$, $P_j$ — activation at weight $u$ and coefficient functions in the relation.
> - $\operatorname{arctanh}$ — inverse hyperbolic tangent.

**Local prediction.** Suppose the $u_j$ are pairwise distinct. The rows $\nabla_U F(U,x)$ over all $x$ span $\mathbb{R}^D$. In fact, restrict any linear relation to $x=v\zeta$ for directions $\zeta$ in an open set giving positive distinct slopes $u_j^\top\zeta$. The gradient formula before scaling gives a combination of the hyperbolic tangents at those slopes and $v$ times one minus their squares. As in the argument at infinity above all coefficients vanish. In particular each vector block of the relation is orthogonal to every such $\zeta$ and so is zero.

The row $\nabla_U G$ is nonzero, since the derivative in any second coordinate is the positive trained readout divided by $m$ times $1-\tanh^2(u_j^{(2)})$. Hence one can choose $D$ independent velocity rows, or $N<D$ rows independent together with $\nabla_U G$. Each rank holds almost surely at random locations because a corresponding minor is real analytic and nonzero somewhere. Its zero set has measure zero by the regular graph argument of the uniform result with zero free parameters and one evaluation of the minor on the product space.

For $N=D$ the inverse function theorem gives local recovery. For $N<D$ the submersion theorem applied to the measurements together with $G$ allows a small change of the test answer keeping the velocities fixed. ∎

> [!notation]
> - $\zeta$ — direction for restricting the gradient to a line.

## Remarks

The guarantee is for each start chosen independently of the locations. A draw required to work simultaneously for all starts needs $2md+1$ locations by [[How many initial velocity measurements predict a trained tanh network]]. Neither count is a lower bound for deliberately designed locations.
