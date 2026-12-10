---
type: open-problem
summary: "Whether the mechanisms found in small models trained on synthetic tasks operate in large language models."
home: "[[Open problems]]"
status: open
review: draft
---

> [!open]
> Do the mechanisms that explain in-context learning in small models trained on synthetic tasks — gradient descent in the forward pass, Bayesian inference over latent concepts, copying by induction heads — operate in large language models pretrained on natural text, or does in-context learning there run on other computations?

## The question

No paper states this question as a conjecture, so there is no conjecture note to show and the question is stated here in words. What the sources do state, precisely, is narrower and points at it:

- [[brown2020language]] say that it is unclear whether few-shot learning in GPT-3 learns new tasks from scratch at inference time or recognizes tasks that were learned during pretraining, and that where a task lies on that spectrum may vary from task to task.
- [[garg2022what]] say that the extent to which non-trivial in-context learning exists in large language models requires further investigation, their own models being trained from scratch on prompts from one function class.
- [[vonoswald2023transformers]] expect their gradient-descent account to explain only a limited part of in-context learning.
- [[shen2023]] state that "the equivalence between ICL and GD remains an open hypothesis": the gradient-descent accounts establish that some choice of transformer weights simulates gradient descent on a task, not that pretrained language models do so, and their own measurements find in-context learning and gradient descent behave differently in pretrained models.

The question, then, is whether the accounts that hold in their settings — [[In-context learning of function classes]], [[In-context learning as gradient descent]], [[In-context learning as Bayesian inference]], the induction-head account — describe what a large language model pretrained on natural text actually computes when it learns from the demonstrations in its prompt. A solution would have to say, for a named mechanism and a named class of pretrained models, either that the mechanism operates there and why, or that it does not and what does.

## What is known

The phenomenon itself is established in both settings. In language models, [[brown2020language]] show that demonstrations in the prompt improve performance on many tasks without gradient updates, and the gain grows with model size. In controlled settings, [[garg2022what]] show that a transformer trained from scratch on prompts from a linear function class predicts as well as the least squares estimator fitted to the same examples.

![[GPT-3 performs tasks from demonstrations without gradient updates]]

![[Transformers in-context learn linear functions as well as least squares]]

The accounts, and how far each reaches:

- **Gradient descent in the forward pass.** [[vonoswald2023transformers]] give a linear attention layer whose forward pass is one step of gradient descent on the squared error of the examples, and find trained layers match the construction; [[akyurek2023what]] prove that a transformer can implement steps of gradient descent on ridge-regularized regression and find that the algorithm a trained model matches changes with its depth. These are statements about models trained on prompts from a function class, in small scales.
- **Bayesian inference over latent concepts.** [[xie2022explanation]] prove that a model fitting a pretraining distribution of mixtures of latent concepts predicts with the posterior over concepts, and show on a synthetic dataset that the in-context behaviour appears with the latent structure. The theorem is about the distribution a model reproduces, not about trained weights, and the dataset is small and synthetic.
- **Copying by induction heads.** [[olsson2022induction]] find that in small attention-only models, removing the heads that score as induction heads removes almost all of the in-context learning; the full-scale models are not ablated, and the paper calls the evidence for large models circumstantial.
- **What the demonstrations contribute in language models.** [[min2022rethinking]] show that random labels barely reduce in-context performance for models up to the size of davinci, so the models use the label space, the input distribution and the format; [[wei2023larger]] show that overriding semantic priors, and learning semantically unrelated input–label mappings, emerge with scale, so the largest models do follow the mappings the demonstrations give.
- **What the pretraining data contribute.** [[han2023]] find a small subset of OPT's pretraining data whose continued pretraining improves in-context learning, with no higher domain relevance to the tasks but more long-tail tokens.
- **Against gradient descent in pretrained models.** [[dai2023]] derive a dual form between relaxed linear attention and gradient descent and report that in-context learning in GPT models of up to 2.7B behaves like finetuning the key and value projections; [[shen2023]] prove that an algorithm equivalent to in-context learning must share its order sensitivity, which batch gradient descent does not have, and measure that in-context learning is far more order-sensitive than GD, SGD and Adam in LLaMa-7B, with output distributions that differ from every gradient-based variant. The two papers measure against different baselines and neither compares against the other's; read together, they do not agree on whether in-context learning behaves like finetuning.

![[Random labels in demonstrations barely reduce in-context performance]]

![[Overriding semantic priors with in-context labels emerges with model scale]]

![[Learning semantically unrelated input-label mappings in context emerges with model scale]]

![[In-context learning of pretrained GPT models behaves like finetuning the key and value projections]]

![[In-context learning and gradient descent differ in their sensitivity to the order of demonstrations]]

![[A small subset of pretraining data supports in-context learning and lacks domain relevance]]

Read together, none of these establishes the link the question asks about: no paper shows that a mechanism identified in a small synthetic setting operates in a large pretrained model, and none identifies what a large pretrained model computes.

## What a solution would have to show

A solution would have to do one of two things, for a named mechanism and a named class of pretrained models:

1. **Show the mechanism operates.** Identify, in a pretrained language model, the computation the account describes, and connect it to the behaviour: for the gradient-descent account, weights or circuits whose forward pass implements the steps on the examples in the prompt, in a model pretrained with the causal language-modeling objective on natural text — the setup of [[Causal language modeling on natural text]], which the constructions of [[In-context learning as gradient descent]] do not cover, since they train on the in-context learning objective. For the Bayesian account, evidence that the posterior over pretraining concepts is what the model computes. For the induction-head account, ablations at scale, which [[olsson2022induction]] did not run.
2. **Show it does not, and what does.** A measurement that separates the candidate computations in a pretrained model — the order-sensitivity test of [[shen2023]] separates in-context learning from batch gradient descent but not among the remaining accounts — together with a positive account of what the model computes instead.

What the results above leave out of either: the scale at which the mechanisms were identified (models of a few million to a few billion parameters, synthetic or small tasks), the objective they were trained with (the in-context learning objective, not causal language modeling on natural text), and the tasks (linear regression, synthetic concept mixtures, small attention-only models). A solution has to cross all three gaps at once, and no paper does; this reading of the field is the page's own.

## Approaches tried

- **Constructions and small-scale training** ([[vonoswald2023transformers]], [[akyurek2023what]], [[garg2022what]]): show that transformers can implement the algorithms and that training on prompts from a function class finds them; stop at models trained on the in-context learning objective, at small scales, and on tasks far from natural text. [[vonoswald2023transformers]] say their account may explain only a limited part of in-context learning.
- **Distributional theory** ([[xie2022explanation]]): proves the Bayesian account for a model that fits a mixture of latent concepts; stops at the distribution rather than trained weights, and at a synthetic dataset whose carry-over to real pretraining data the paper leaves open.
- **Circuit analysis** ([[olsson2022induction]]): ties in-context learning to induction heads by ablation in small attention-only models; stops at models too small to ablate at scale, and calls the evidence for large models circumstantial.
- **Behavioural probes in language models** ([[min2022rethinking]], [[wei2023larger]], [[brown2020language]]): establish what the demonstrations contribute — label space, format, input distribution, and, at large scale, the input–label mappings themselves — without identifying a mechanism.
- **Comparison with finetuning** ([[dai2023]], [[shen2023]]): compare in-context learning with explicit finetuning and with gradient descent on sub-models in pretrained models; [[dai2023]] finds similarities up to 2.7B parameters on classification tasks, [[shen2023]] finds the two behave differently in LLaMa-7B and proves the equivalence cannot hold for order-stable algorithms. Neither identifies what in-context learning computes, and neither compares against the other's baseline.
- **Pretraining-data analysis** ([[han2023]]): finds which pretraining instances support in-context learning and what they look like; correlational, and silent on the mechanism.
