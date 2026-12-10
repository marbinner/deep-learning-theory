---
type: definition
kind: procedure
summary: Activation patching is a procedure that restores one component's activation from a clean run of a model into a run on a corrupted input, and measures how much of the clean behaviour returns.
source: "[[zhang2024best]]"
locator: "Section 2.1, Activation patching"
review: draft
---

**Activation patching** is a procedure that localizes a behaviour of a trained model to its components by intervening on their activations. It makes three runs of the model: a **clean run** on an input $x$ that elicits the behaviour, in which the activations of the components to be tested are cached; a **corrupted run** on a second input $x'$, in which the information the behaviour needs is changed; and a **patched run** on $x'$ in which the activation of one component at one position is set to the value it took in the clean run. The **patching effect** of the component is the amount by which the patched run recovers the behaviour of the clean run, measured by a chosen metric on the model's output, and it is the [[Indirect effect of a mediator|indirect effect]] of that component at that position. Repeating the procedure for every component of a kind, such as every attention head, gives a map of the components on which the behaviour depends.

```quote
Activation patching, also known as causal tracing, interchange intervention, causal mediation analysis or representation denoising, is a standard tool for localization in language models (Vig et al., 2020; Meng et al., 2022). The method attempts to pinpoint activations that causally affect on the output. Specifically, it involves 3 forward passes of the model: (1) on a clean prompt while caching the latent activations; (2) on a corrupted prompt; and (3) on the corrupted prompt but replacing the activation of a specific model component by its clean cache. For instance, the clean prompt can be “The Eiffel Tower is in” and the corrupted one with the subject replaced by “The Colosseum”. If the model outputs “Paris” in step (3) but not in (2), then it suggests that the specific component being patched is important for producing the answer (Vig et al., 2020; Pearl, 2001).
```

## Remarks

The procedure has choices that the definition leaves open, and the results on this page show that they change what it localizes: how $x'$ is made from $x$, which tokens of it are changed, which metric measures the patching effect, and how many adjacent layers the intervention covers. The source calls the choice of $x'$ the **corruption method**; its two examples are Gaussian noising, which adds noise to the embeddings of the tokens that carry the key information, and symmetric token replacement, which replaces those tokens with other tokens that keep the prompt in distribution. [[meng2022locating]] call the same procedure causal tracing.

The three runs are a causal mediation analysis, and the patching effect is the indirect effect of the component in the sense of [[mueller2024quest]]: the difference in a target metric between the model as it runs and the model in which the mediator is set to a counterfactual value. The intervention is on a hidden state and not on the parameters, so it asks which state the behaviour reads, not which weights store it.
