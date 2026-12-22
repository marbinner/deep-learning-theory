---
type: phenomenon
summary: "In transformer language models trained on text, induction heads form in a narrow early window of training at the same time as a jump in in-context learning, and ablating them removes most in-context learning of small models."
home:
  - "[[Architectures]]"
  - "[[Phenomena]]"
  - "[[Scale and emergence]]"
prerequisites: ["[[In-context learning]]"]
frameworks: []
architectures: ["[[Transformers]]"]
status: partial
review: draft
---

> [!claim]
> In transformer language models trained on text, [[Induction head|induction heads]] — attention heads that complete a repeated pattern — form in a narrow window early in training at exactly the time that the [[in-context learning score]] jumps, and removing the heads that score as induction heads at test time removes almost all of the in-context learning of small attention-only models, which the paper says appears to come from these heads.

**Induction heads** are attention heads that, when a sequence of tokens repeats, attend to the token that followed the present token the previous time and raise its logit, so that the model completes the pattern `[a][b] ... [a] -> [b]`. The heads were named in the authors' previous paper on two-layer attention-only models; [[olsson2022induction]] gives their exact empirical definition on repeated random token sequences and reports that they form in a narrow window of early training in which the model's in-context learning jumps. The observation matters because it connects a mechanism inside attention to a behaviour usually studied at the level of the whole model. For the small attention-only models the evidence is causal — the ablations, and the smeared-key experiment, which the paper also calls interventional — while for large models and for small models with MLPs the paper describes it as correlational or only suggestive.

## The phenomenon

The behaviour is defined on a repeated random token sequence: an attention head is an induction head when it both matches prefixes and copies, as [[olsson2022induction]] define them.

![[Induction head]]

The measure of the model-level behaviour is the in-context learning score: the loss of the 500th token minus the average loss of the 50th token, as [[olsson2022induction]] compute it.

![[In-context learning score]]

The 34 decoder-only transformers of [[olsson2022induction]] come from four series — two small series trained for this work, a set of full-scale models taken from Askell et al., and a smeared-key series — and the paper follows one run of training per model through saved snapshots. The in-context learning score of these models develops abruptly in a narrow window of early training and is then roughly constant for the rest of training.

![[Induction heads form during the phase change of in-context learning]]

The strongest evidence is causal, and it comes from head ablations run on the small models: removing the heads that score as induction heads at test time removes almost all of the in-context learning of small attention-only models, which [[olsson2022induction]] say appears to come from these heads, and also decreases it in the small models with MLPs, though only suggestively there. The full-scale models are not ablated.

![[Removing induction heads removes most in-context learning of small models]]

The authors present six complementary lines of evidence, in [[olsson2022induction]], that induction heads may be the mechanistic source of general in-context learning: macroscopic co-occurrence (Argument 1); macroscopic co-perturbation, the smeared-key experiment (Argument 2); direct ablation at test time (Argument 3); specific examples of induction-head generality — literal copying, translation and abstract pattern matching (Argument 4); the mechanistic plausibility of the two-head circuit (Argument 5); and continuity from small to large models (Argument 6). The two side checks that support Argument 1 are that the window does not correspond to a scheduled change in the learning rate or the weight decay (the paper notes the learning-rate warm-up is the one hyperparameter change inside the range, ramping up over the first 1.5 billion tokens), and that some small models trained on a different dataset show the phase change develop in the same way. Of the smeared-key result the paper says that it suggests induction heads are the minimal mechanism for greatly increased in-context learning, while cautioning that one should not make too strong an inference about large models on this evidence.

### When they form

The window has been measured across many training runs. [[aoyama2026predicting]] read one number off each run, the [[Emergence point of induction heads|step at which the prefix-matching score starts to rise]], and fit it for 35 language models.

![[The update at which induction heads emerge follows a power law in batch size and context length]]

So the window starts after fewer updates when each update shows the model more text, and the size of the model has no significant effect in the fit. Whether a head forms at all depends on the data. On sequences with controlled repeats, heads form only above [[Induction heads form above a boundary in the frequency and reliability of repeated bigrams|a boundary in two numbers]]: how often a token has occurred before in the context, and how often it is then followed by the same token as before.

## The smallest model that shows it

Induction heads do not form in the one-layer models of the study; the paper notes that induction heads require a composition of attention heads, which is only possible with two or more layers, and that in its models they occur in 2-layer attention-only models but not 1-layer ones. In the two-layer models of [[olsson2022induction]] the first head is a [[Previous token head|previous token head]], which copies information from the previous token into each token, and the second head's key circuit K-composes with the subspace that head writes to. The one-layer model is the exception the authors point to in both directions: no induction heads form, and no in-context learning score develops. The smeared-key models report the same thing from the other side: with the trainable per-head smear, in-context learning does form for one-layer models, where it did not before, and it forms earlier for two-layer and larger models. The paper draws from this that the experiment suggests induction heads are the minimal mechanism for greatly increased in-context learning, while cautioning that one should not make too strong an inference about large models on this evidence.

For theory the model can be made smaller still. In a two-layer transformer that looks up a label in its context, trained from zero on the exact loss, the weights [[Population gradient descent from zero confines an in-context lookup transformer to nineteen parameters|stay in a family with 19 parameters]], and in simulations three of them become large. They are the previous-token step, the matching step and the readout of an induction head. With only these three trained, the time at which the head forms is known up to a constant factor.

![[The formation time of an induction head grows as the square of the number of context pairs]]

In this model a longer context delays the head, while in the language models above it brings it after fewer updates. The minimal model isolates one effect, that there are more wrong places to attend to. In natural text a longer context also brings more tokens and more repeats per update.

A model with two trained matrices, one in each layer, has been followed from its start until it solves its task. On sequences in which each token depends on the one before it, by a rule that changes from sequence to sequence, [[Layerwise training writes a latent causal tree into the first attention layer|training the first layer and then the second]] provably gives an induction head that predicts almost as well as possible. The context has to be long compared with the alphabet. The same theorem covers other fixed patterns: if each token depends on some other earlier position, the first layer attends there and not to the previous token. In this model the previous-token head is the answer to a property of the data.

## Explanations

The explanation [[olsson2022induction]] gives for how an induction head is built is the two-head circuit: a previous token head copies information from the previous token into each token, and the induction head's query-key circuit K-composes with it, so that the induction head compares the present token with the token that preceded each earlier position and attends where the two match. A copying circuit with a positive eigenvalue then raises the logit of the attended token. This is the most basic form the paper describes, established on a single reverse-engineered two-layer attention-only head; for the heads with more complex behaviour the paper says reverse engineering is beyond it and hypothesises that they use more complex QK terms and match more abstract features.

That account says what the circuit is, not why training finds it. For the previous-token head there is an answer in a simplified model that is trained one layer at a time: [[The gradient of the first attention layer is largest at the parent of a token|the gradient on the first layer is largest at the position on which a token depends most]], and in text made by a Markov chain this is the position before it. Two theorems on another simplified transformer say what makes the pull towards the circuit stronger or weaker. Repeats of the relevant pair [[Repeating the relevant pair multiplies the gradient towards the induction head|multiply the gradient]], and an answer that the model has already memorized [[A memorized association scales down the gradient towards the induction head|scales it down]]. Both compare gradients at the same weights and give no formation time. When a transformer has more than two layers, several induction heads are possible, and [[Which induction head wins depends on the initial strength of parts outside it|which one forms depends on the initialization]] in a way that the strength of its own parts does not fully predict.

What would tell the explanations apart is causal evidence at scale. The ablations are the causal evidence the paper has, and they exist only for the small models, where they show, [[olsson2022induction]] report, that "almost all" of the in-context learning comes from the heads that score as induction heads. For models with MLPs the ablation cannot separate the roles of the two layer types, and the paper says the evidence there is only suggestive; for large models the evidence stays correlational.

## How robust is it?

The score jump is robust to the choice of token indices, and, as [[olsson2022induction]] check, the phase change develops in the same way in the small models trained on a different dataset (internet books only). It is not a scheduled artifact: the window does not correspond to a scheduled change in learning rate, warm-up or weight decay, and the weight-decay reduction in the small models (at about 4750 steps, roughly 5 billion tokens) happens beyond the range in which the phase change occurs; the only hyperparameter change inside the window is the learning-rate warm-up, which ramps up over the first 1.5 billion tokens. The pattern holds across model sizes and architectures, with the one-layer model the exception. The paper notes that in practice heads do not exhibit the two properties perfectly and that its measurements give a continuum, with a clear subset of heads that show them much more than random chance.

## What is not understood

No theory gives the step at which induction heads form in a language model. The power law above is a fit. The proof of a formation time is for three parameters, and the proof that training ends in an induction head is for two matrices trained one after the other from a chosen start. How the frequency and the spacing of repeats set the time is the open problem [[Birth of an induction head]].

Three curiosities are left unexplained by [[olsson2022induction]]. The in-context learning score is roughly constant across model sizes once the phase change has happened, which the authors call surprising. The order in which the loss decreases across token indices switches at the phase change, and why is not known. And models above 16 layers start to show a small number of heads that score well on prefix search but get a negative score on copying, so they are not induction heads; the authors name these "anti-copying prefix-search" heads and leave the question open. The authors also note that other composition mechanisms may form at the same time as induction heads, so the heads may not be the only mechanism.