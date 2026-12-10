---
type: concept
summary: "The mechanism by which gradient descent at the edge of stability limits its own sharpness."
home: "[[Training dynamics]]"
prerequisites: ["[[Edge of stability]]"]
frameworks: []
models: []
explains: ["[[Edge of stability]]"]
status: partial
review: draft
---

> [!claim]
> At the edge of stability, full-batch gradient descent limits its own sharpness: as the iterates grow along the top Hessian eigenvector, the cubic term of the loss pushes them in the direction that lowers the sharpness, until the sharpness falls back below $2/\eta$ and the iterates shrink again — a negative feedback loop that keeps the sharpness near the threshold and the trajectory close to projected gradient descent on the stable set.

**Self-stabilization** is the mechanism by which full-batch gradient descent keeps the sharpness — the largest eigenvalue $\lambda_{\max}(H)$ of the Hessian of the training loss — bounded around the stability threshold $2/\eta$, where $\eta$ is the step size, even though the force of [[Progressive sharpening]] keeps raising it. [[damian2023self]] introduced it as an implicit bias of gradient descent: unlike progressive sharpening, which holds only for particular loss functions, self-stabilization is a general property of gradient descent that follows from the cubic term the quadratic Taylor expansion leaves out. The mechanism matters because it explains why training does not diverge above the threshold: the descent lemma no longer guarantees that a step decreases the loss once the sharpness reaches $2/\eta$, yet the loss keeps falling and the sharpness keeps hovering near the threshold, which [[cohen2021gradient]] reported across architectures and tasks. [[damian2023self]] turns the feedback loop into a proof under assumptions it states on the loss and verifies numerically, and shows that gradient descent then implicitly solves a constrained minimization problem.

## Intuition

The sharpness of a loss at a point is the largest eigenvalue of its Hessian, and its gradient points in the direction in which the sharpness rises most steeply. [[damian2023self]] records the identity that drives the whole mechanism:

![[Gradient of the sharpness is the third derivative along the top eigenvector]]

The identity says that when the top Hessian eigenvalue is unique, the gradient of the sharpness is the third derivative of the loss evaluated twice on the top eigenvector. In words: moving along the top eigenvector changes the sharpness, and the direction of that change is the third derivative along the same vector. This is exactly the term a quadratic Taylor expansion of the loss leaves out, and [[damian2023self]] names it the self-stabilization property.

While the sharpness is below $2/\eta$, gradient descent moves in a direction that increases it, and the sharpness rises — this is [[Progressive sharpening]], which [[damian2023self]] takes as an assumption along the constrained trajectory:

![[Progressive sharpening along the constrained trajectory]]

Once the sharpness crosses $2/\eta$, the iterates grow along the top eigenvector, as they would on a quadratic whose sharpness exceeds the threshold. But as they grow, the loss is no longer locally quadratic: the cubic term $\nabla^3_\theta\mathcal{L}(u,u)$ — the gradient of the sharpness — biases the trajectory in the direction that *lowers* the sharpness. [[damian2023self]] tells the story this way: as the iterates diverge in the $u$ direction, the strength of this movement in the $-\nabla_\theta\lambda_{\max}(H)$ direction grows until it forces the sharpness below $2/\eta$, at which point the iterates in the $u$ direction shrink and the dynamics re-enter the quadratic regime. The pull back grows with the displacement, so neither the sharpness nor the displacement can grow without bound: the loop is self-stabilizing.

[[damian2023self]] describes the loop in four stages: progressive sharpening, while the sharpness is below the threshold; blowup along the top eigenvector, once it crosses; self-stabilization, as the cubic term pushes back; and return to stability, once the sharpness falls below the threshold again.

## The smallest model that shows it

The mechanism is clearest in a loss for which the sharpness and the displacement follow a small dynamical system. [[damian2023self]] builds one from a cubic Taylor expansion around a fixed reference point on the constrained trajectory, tracking the displacement $x_t$ along the top eigenvector and the change in sharpness $y_t$. Because $x_t$ changes sign at every step, [[damian2023self]] couples the magnitudes to a continuous-time system in the envelopes $\xi(t)$ of the displacement and $\psi(t)$ of the sharpness change:

$$\xi'(t)=\xi(t)\,\psi(t),\qquad \psi'(t)=\alpha-\beta\,\frac{\xi(t)^2}{2},$$

where $\alpha>0$ is the progressive sharpening force and $\beta$ the stabilization force at the reference point. The first equation says the displacement grows when the sharpness is above the threshold ($\psi>0$) and shrinks when it is below; the second says the sharpness rises at rate $\alpha$ while the displacement is small, but falls once the displacement exceeds $\sqrt{2\alpha/\beta}$. The two equations are a negative feedback loop, and [[damian2023self]] shows they have a conserved quantity that bounds both:

![[The sharpness of the simplified dynamics has a conserved quantity and bounded fluctuations]]

The conserved quantity is the level curve of a Lotka-Volterra predator-prey invariant, and [[damian2023self]] shows it forces the displacement to stay between its initial value and $O\bigl(\sqrt{\log(\delta/\xi(0))}\bigr)$ and the sharpness change to stay within $O\bigl(\sqrt{\alpha\log(\delta/\xi(0))}\bigr)$: the fluctuations are $\tilde O(\sqrt{\alpha})$ in the sharpness and $\tilde O(\delta)$ in the unstable direction, where $\delta=\sqrt{2\alpha/\beta}$ is the deviation scale. This is the smallest model that shows the self-stabilization: the sharpness cannot run away because the displacement that would raise it also raises the pull that lowers it.

## Formal statement

The simplified dynamics of the previous section are a heuristic; [[damian2023self]] proves the general statement under assumptions on the loss. The predicted dynamics of the deviation from the constrained trajectory have a two-dimensional form with time-dependent coefficients:

![[The predicted dynamics of the edge of stability form a two-dimensional system]]

The main theorem then says that, under the assumptions [[damian2023self]] states on the loss — a single unstable eigenvalue with an eigengap, bounds on the third derivative of the loss, and non-worst-case conditions in the directions orthogonal to the top eigenvector, all verified numerically in the source — the predicted dynamics track the true gradient descent trajectory:

![[The predicted dynamics track the loss, the sharpness and the deviation from the constrained trajectory]]

The theorem gives the loss, the sharpness and the distance from the constrained trajectory at every iterate up to higher order terms, for a horizon of $O(\varepsilon^{-1})$ steps. As a consequence, [[damian2023self]] shows that gradient descent implicitly solves a constrained minimization problem: it tracks projected gradient descent on the set where the sharpness is at most $2/\eta$.

![[Gradient descent tracks projected gradient descent at the edge of stability]]

Together these results say that the feedback loop of the Intuition section is not merely a picture: under the stated conditions, [[damian2023self]] shows that the gradient descent trajectory follows the constrained trajectory plus a rapidly oscillating process whose size the conserved quantity bounds, so the sharpness stays near $2/\eta$ and the trajectory does not diverge.

## Evidence and limits

[[damian2023self]] verifies its assumptions numerically rather than deriving them. In Appendix E it checks the bounds on the second and third derivatives of the loss and the eigengap on a three-layer MLP, a three-layer CNN, a ResNet18 and a two-layer transformer, and stops training once the second Hessian eigenvalue reaches $1.9/\eta$, to ensure a single unstable eigenvalue. In Section 6 it replicates the experiments of [[cohen2021gradient]] on a 3-layer MLP and a 3-layer CNN trained with mean squared error on a 5,000-example subset of CIFAR-10 and a 2-layer transformer trained on SST-2, and reports that the predicted dynamics track the loss, the sharpness and the distance from the constrained trajectory, with the gradient descent trajectory and the constrained trajectory remaining close throughout training while the gradient flow trajectory diverges from it.

The limits are the ones [[damian2023self]] states. The analysis assumes a single unstable eigenvalue and leaves the case of several to future work; the source reports that the dynamics appear more chaotic when several eigenvalues are unstable. It assumes progressive sharpening along the constrained trajectory and does not explain its origin. The theorem is local: it couples the true and the constrained trajectories for $O(\varepsilon^{-1})$ steps and does not prove convergence to a stationary point of the constrained problem. The assumptions are conditions on the run that the source verifies empirically on the architectures it tests, not conditions proved for all networks.

## Relation to other ideas

Self-stabilization is the explanation of the [[Edge of stability]] that [[damian2023self]] gives, and it rests on [[Progressive sharpening]]: the sharpness rises to the threshold by progressive sharpening, and is kept near it by self-stabilization. The threshold $2/\eta$ is the one of [[Gradient descent diverges on a quadratic above the stability threshold]], which the self-stabilization analysis generalizes by adding the cubic term that the quadratic approximation leaves out.

Other explanations of the edge of stability are proved in different settings and are not the same statement. [[damian2023self]] records in its related work that [[arora2022understanding]] analyzes progressive sharpening and the edge of stability for normalized gradient descent close to the manifold of global minimizers, where the iterates follow a flow on the manifold that decreases the largest Hessian eigenvalue ([[Normalized gradient descent at the edge of stability reduces the sharpness]]); that analysis is for a normalized step and a manifold of minimizers, where the self-stabilization analysis is for plain full-batch gradient descent and a single top eigenvector. [[damian2023self]] also records that [[ahn2022understanding]] argues that gradient descent need not converge to a minimizer when the sharpness exceeds the threshold, which the wiki states as a non-convergence result for almost every initialization ([[Gradient descent cannot converge above the stability threshold]]). The self-stabilization analysis, the sharpness-reducing flow and the non-convergence argument are related but distinct; [[damian2023self]] leaves the relation between them open.
