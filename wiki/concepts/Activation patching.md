---
type: concept
summary: "A causal intervention that restores one component's activation from a clean run into a corrupted run, to locate the components a behaviour depends on."
aliases: [Causal tracing, Interchange intervention]
home: "[[Interpretability]]"
prerequisites: ["[[Circuit]]", "[[Transformers]]"]
frameworks: []
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> Activation patching locates the components that a behaviour depends on by restoring one component's activation from a clean run into a corrupted run, and what it localizes depends on how the input is corrupted and on the metric that measures the effect.

**Activation patching** is a causal intervention on a trained network: the model is run on a clean input and on a corrupted one, and then the activation of one component in the corrupted run is replaced by its value in the clean run, so that the effect of that component on the output can be measured. It is a standard tool for localization in language models and a foundational technique of circuit analysis ([[zhang2024best]]). The same procedure is also called causal tracing, interchange intervention, causal mediation analysis and representation denoising ([[zhang2024best]]). This page states the procedure and the quantity it measures, reports the findings on how its choices change what it finds, and places it among the other methods of interpretability.

## Intuition

The method is counterfactual. A prompt has an answer, and a change to the prompt removes the information the answer needs, so the model answers differently. If putting back one internal activation from the unchanged run restores the answer, the component at that position carried the information. The three runs are the clean run, the corrupted run and the patched run, and the last differs from the middle one in a single activation.

A transformer makes the intervention well defined, because each layer adds its output to a residual stream that every later layer reads. The state at a layer and a position is the sum of the embedding and of the outputs of the components before it, so replacing that state replaces one term of a sum that the rest of the network reads ([[meng2022locating]]). The intervention is on a hidden state and not on a weight, so the method asks which state the behaviour reads, and not which parameters store it.

Two things can go wrong, and the results below measure them. The corrupted input may be one that the model never sees in training, so the corrupted run may break the mechanism that the method is trying to localize, and not only remove the information the answer needs. And the metric may be blind to a component that lowers the output rather than raising it, so a component on which the behaviour depends can go undetected ([[zhang2024best]]).

## The smallest model that shows it

The smallest case in the sources read here is one state of one prompt. On a factual recall prompt such as "The Space Needle is in downtown", the model predicts "Seattle". Adding Gaussian noise to the embedding of the subject tokens lowers the probability of the correct object, and on average over 1000 prompts restoring the state at layer 15 of the last subject token raises it again ([[meng2022locating]]). One state, one position and one layer are enough to see the effect, and the same procedure over every state of a kind gives the map from which the localization is read.

![[Causal tracing localizes factual recall to middle-layer MLP states at the last subject token]]

The map is the result: the effect of restoring a state is plotted against its layer and its token position, and a peak at one site says that the behaviour is mediated there. The same procedure with attention heads in place of states is what the circuit analyses use ([[zhang2024best]]).

## Formal statement

The definition below fixes the three runs and the patching effect. It is written for a component at a position of the input, and it leaves open how the corrupted input is made, which metric measures the effect, and which component the intervention is applied to.

![[Activation patching (definition)]]

The quantity that the procedure measures is the indirect effect of the component: the difference in a target metric between the model as it runs and the model with the component set to a counterfactual value.

![[Indirect effect of a mediator]]

The task in which most of the findings below are stated is a next-token prediction task on prompts that describe a subject and a relation, and the object that completes the fact is the answer. The other findings are on [[Indirect object identification task|indirect object identification]], a next-token prediction task on sentences in which one of two names is repeated as the subject and the other is the answer.

![[Factual recall task]]

## Evidence and limits

Each result below varies one choice of the procedure and holds the rest as the source had them.

The corruption method changes which layers are localized. The same prompts and the same metric give a peak at early-middle MLP layers under one method and no salient peak under the other.

![[The corruption method changes the layers at which activation patching localizes factual recall]]

The metric changes which components are detected. A component that hurts the behaviour lowers the probability of the correct answer, and a metric that cannot fall below zero on the corrupted run cannot see it.

![[Probability as a patching metric cannot detect components that hurt the behaviour]]

Which token is corrupted changes which components are found. [[zhang2024best]] say that replacing the second occurrence of the subject by the indirect object traces the value or the position of the indirect object, while changing the first occurrence and the indirect object traces where the model processes their values.

![[Which token is corrupted changes which attention heads activation patching finds]]

The window of layers that are patched at once changes the size of the effect. Patching several adjacent layers jointly gives a larger peak than patching them one at a time and adding the effects.

![[Sliding-window patching gives a larger effect than patching one layer at a time]]

The limits follow from these findings and from what the sources say about them.

- **The models are up to 20 billion parameters.** The experiments are on decoder-only language models of up to 20 billion parameters, on factual recall and on indirect object identification; [[zhang2024best]] say that their own experiments leave other architectures and larger models to future work.
- **The method localizes and does not explain.** A patching effect says where a computation is mediated. [[meng2022locating]] state the mechanism, that middle-layer MLPs act as key-value memories, as a hypothesis, and test what the component computes by editing the weights rather than by reading the causal trace alone.
- **A component can be important without a large single-state effect.** [[meng2022locating]] restore runs of ten adjacent MLP layers, because single MLP states have negligible effect on their own, and [[zhang2024best]] find that single-layer patching gives a weak peak.
- **The corrupted input may be off distribution.** [[zhang2024best]] give tentative evidence that Gaussian noising puts the internal computation off the distribution of the clean runs, and they do not claim that the localizations obtained with it are illusory. Whether a localization that changes with the method is an artefact of the method is the subject of [[Interpretability illusions]].
- **One direction is tested.** The experiments restore clean activations into a corrupted run. [[zhang2024best]] say that the other direction, patching corrupted activations into a clean run, is also in use and is not compared in their study.

## Relation to other ideas

**Path patching.** Activation patching intervenes on one activation. Path patching, as the account of indirect object identification below uses it, replaces the activations along the paths from one component to a set of downstream components with those from a counterfactual input, and [[zhang2024best]] call it a more sophisticated and more surgical version of the same intervention. The account of indirect object identification in the wiki is found with path patching, and [[zhang2024best]] say that the extensive manual inspection of the circuit and path patching are both necessary to discover it fully.

![[A circuit of 26 attention heads implements indirect object identification in GPT-2 small]]

**Circuit discovery.** A circuit is a subgraph of the computational graph that is responsible for a behaviour ([[Circuit]]). Automatic circuit discovery applies the same kind of intervention to the edges of the graph: [[conmy2023towards]] visit the edges from the output to the input and remove an edge when the KL divergence between the model's output and the subgraph's output rises by less than a threshold. The result on that page is the comparison of that procedure with the circuit found by hand.

![[Automated circuit discovery recovers the IOI circuit better than baselines]]

**Ablation.** Ablation removes a component, replacing it by its mean over a reference distribution or by zero, while activation patching replaces it by a value from another run of the same model ([[Circuit]]). The two procedures differ in the value that replaces the component.

**Causal mediation analysis.** The procedure is an instance of causal mediation analysis, in which the component is a mediator between the input and the output and the patching effect is its indirect effect ([[mueller2024quest]]). The framework states the choice of the counterfactual value as a separate decision, and the results above show that the choice changes the answer. The stronger claim, that a high-level algorithm is a faithful description of what the network computes, is the subject of [[Causal abstraction]].

**Probing.** [[Probing]] reads information out of an activation with a classifier and does not intervene on the model, while activation patching intervenes and measures the effect on the output. The two therefore answer different questions about a component.

**Model editing.** [[meng2022locating]] use the states that the causal trace implicates to choose where to write a new fact into the weights. The question of where a language model stores a fact, and whether editing the weights changes what it knows, is the subject of [[Factual recall and model editing]].
