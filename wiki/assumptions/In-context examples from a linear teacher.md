---
type: assumption
summary: The in-context examples are the values of one linear function drawn at random, with no noise on their labels.
axis: target
source: "[[vonoswald2023transformers]]"
locator: "Section 3"
models: ["[[Linear regression]]"]
implies: ["[[Noiseless linear target]]"]
review: draft
---

Each task of an in-context learning experiment is one linear function. The weight vector $\beta$ of that function is drawn from $\mathcal{N}(0, I)$ once for the task, the inputs $x_i$ of its examples are drawn from a distribution the experiment fixes, and the labels are the values of the function,

$$y_i = x_i^\top \beta ,$$

with no noise added. Every example of a prompt therefore comes from the same function, and that function is new to the prompt: it is drawn when the prompt is drawn, and it is not seen again. The coefficient vector $\beta$ is the one [[Linear model with additive noise]] declares, with the noise that condition adds set to zero.

```quote
We focus on solvable tasks and similarly to Garg et al. (2022) generate data for each task using a teacher model with parameters $W_{\tau}\sim\mathcal{N}(0,I)$. We then sample $x_{\tau,i}\sim U(-1,1)^{n_{I}}$ and construct targets using the task-specific teacher model, $y_{\tau,i}=W_{\tau}x_{\tau,i}$. [...] Since we use a noiseless teacher for simplicity, we can expect our regression tasks to be well-posed and analytically solvable
```

## Remarks

- The distribution of the inputs is not part of this condition: it is the same assumption in [[vonoswald2023transformers]], where the inputs are uniform on $[-1,1]^{10}$, and in [[akyurek2023what]], where they are standard Gaussian. What the two share, and what the statements of this page rest on, is the linear target with no noise.
- The teacher weight is written by the source as `W_\tau`, a matrix of the task, and this note writes it as the coefficient vector $\beta$ of [[Linear regression (definition)|linear regression]]. The source's tasks are one-dimensional in the output, so the two agree.
- [[akyurek2023what]] add Gaussian noise of variance $\sigma^2$ to the labels in one set of experiments (their Section 4.3), so the condition does not hold there; the statements that use the noiseless version of this condition are about the noiseless experiments.
- A weaker condition on the same part of the setup is [[noiseless linear target]], which fixes no distribution for the weight vector. The distribution of the inputs is a condition on the data, which this note does not fix.
