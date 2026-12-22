---
type: conjecture
summary: "On algorithmic tasks a model can fit its training set before its representation has the structure of the task, and test accuracy waits until that structure forms; with a trained decoder, relative speeds decide the outcome."
status: open
provenance: published
source: "[[liu2022towards]]"
locator: "Section 1, Section 4.1 and Section 4.2"
explains: ["[[Grokking]]"]
about: ["[[Grokking]]"]
models: ["[[Modular arithmetic tasks]]"]
architectures: ["[[Multilayer perceptron]]", "[[Transformers]]"]
review: draft
---

On a task given by the table of a binary operation, generalization is attributed to a representation of the inputs that has the structure of the operation, for example embeddings of the residues on a circle. Fitting the training set does not need that structure. Where the structure forms more slowly than the training set is fitted, test accuracy waits for it.

With trained embeddings and a trained decoder, their relative speed decides the outcome. There is no delay when the embeddings learn faster than the decoder, but not by too much. A fast and capable decoder memorizes, and grokking lies between the two. An extremely slow decoder also generalizes late, because its own training takes long. The source reads this off a toy model and conjectures that it holds more generally.

```quote
Generalization can be attributed to learning a good representation of the input embeddings, i.e., a representation that has the appropriate structure for the task [...] As expected, a fast decoder coupled with slow representation learning (bottom right) lead to memorization. In the opposite extreme, although an extremely slow decoder coupled with fast representation learning (top left) will generalize in the end, the generalization time is long due to the inefficient decoder training. The ideal phase (comprehension) requires representation learning to be faster, but not too much, than the decoder. [...] grokking is sandwiched between comprehension and memorization [...] Early on, the model is able to perfectly fit the training set while having no generalization. [...] Eventually, validation accuracy starts to increase, and perfect generalization coincides with the PCA projecting the embeddings into a circle in 2D.
```

## Remarks

- **How strong the claim is.** The toy model adds or multiplies the embeddings of the two inputs and passes the result to a decoder. The tasks are addition without a modulus and the permutations of three elements. The step to other models is a conjecture: "many of the principles which we saw dictate the training dynamics in the toy model also apply more generally" (Section 4.2). For its transformer the source shows that the structure appears together with generalization. It says that it is "challenging to show explicitly that generalization only occurs when a structure exists".
- **Which part is from which paper.** The first paragraph is the common ground of [[liu2022towards]], who look at embeddings, and [[mallinar2024emergence]], who look at the average gradient outer product of the predictor. The second is only in [[liu2022towards]].
- **A stronger version that is not stated here.** [[mallinar2024emergence]] write that emergence in modular arithmetic "arises entirely from feature learning, independently of other aspects of modeling and training". They show it for Recursive Feature Machines, which fit the training set exactly at every iteration. For networks, a figure in their own appendix speaks against the second half: with plain stochastic gradient descent and no regularization, the test accuracy does not reach 100%, and with weight decay or a penalty on the gradient outer product it does (Appendix Figure 5).
- **What would speak against it.** Test accuracy that rises before a measure of the structure has moved. Or a structure that is complete long before the test accuracy rises: then something else, such as the removal of a memorizing solution, sets the time. [[Grokking proceeds through memorisation, circuit formation and cleanup]] comes close to this case. There the circuit grows slowly after the fit, but the test accuracy rises only in a later phase, in which memorizing components are removed. Or inputs that already have the structure, with the delay unchanged.
- **How the source rates grokking.** It says that the position between comprehension and memorization "seems to imply that it is an undesirable phase that stems from improperly tuned hyperparameters" (Section 4.1). In its transformer, dropout in the decoder makes the delay vanish.
- **Next to other explanations.** [[Grokking arises when a network first fits in the lazy regime and leaves it late]] says that the features hardly change until the training set is fitted. This one says only that they are not finished by then, so a run in which they change gradually from the start fits this one and not the other. [[Grokking occurs when a slowly learned generalising circuit is more norm-efficient than the memorising one]] also has a structure that is learned slowly, and adds why the structured solution wins.
