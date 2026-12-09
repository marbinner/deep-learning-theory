---
type: assumption
aliases: [Sharpness below the stability threshold]
summary: The sharpness at every iterate of full-batch gradient descent is below two over the step size, so the descent lemma keeps the loss decreasing.
axis: algorithm
about: ["[[Progressive sharpening]]"]
review: draft
---

The step size $\eta$ of [[Gradient descent (definition)|gradient descent]] is fixed, and at every iterate $\theta_t$ the sharpness satisfies

$$\lambda_{\max}\bigl(H(\theta_t)\bigr) < \frac{2}{\eta},$$

where $H(\theta_t)$ is the Hessian of the training objective at $\theta_t$.

## Remarks

- Under this condition the descent lemma gives a decrease of the training objective at every step, which is what classical analyses of gradient descent assume; the paper of [[damian2023self]] writes the descent-lemma half: for any $\eta<2/\ell$, the descent lemma guarantees that the loss will decrease. The condition is a condition on the run: it says nothing about whether the iterates meet it, and [[cohen2021gradient]] reports that for neural network objectives the sharpness generally reaches $2/\eta$.
- [[cohen2021gradient]] reports that for standard architectures on CIFAR-10 the sharpness rises to $2/\eta$ and beyond, so a fixed step size that meets the condition is so small that training is impractically slow; the paper calls such a step size stable.
