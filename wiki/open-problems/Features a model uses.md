---
type: open-problem
summary: "Under what conditions does a feature readable by a linear probe causally affect the output on naturally occurring inputs?"
home: "[[Open problems]]"
prerequisites: ["[[Linear probes]]", "[[Activation steering]]"]
status: open
review: draft
---

> [!open]
> Under what conditions does a feature readable by a linear probe causally affect a model's output on naturally occurring inputs?

## The question

A [[Linear probes|linear probe]] is a [[Probing classifier|probing classifier]] fitted to a model's internal representations, whose output is a linear function of the representation. Its accuracy shows that the property it predicts is linearly decodable from the representation; it does not by itself show that the model uses the property, and a probe can reach high accuracy through memorization when its capacity is not controlled ([[hewitt2019designing]]). The survey of probing classifiers by Belinkov ([[belinkov2022probing]]) states that probing reports a correlation between a representation and a property, and that an intervention is needed to ask whether the model's predictions depend on the property.

No paper states this question as a conjecture, and this page states none. Several parts of the question are not fixed by any source, and a precise statement would have to fix them.

- **The feature.** A feature readable by a linear probe can be the property itself, which some linear map of the representation recovers, or the direction of the fitted probe. The two are not the same: a property can be linearly decodable from overlapping directions, and a property can be present in the representation nonlinearly while no linear probe recovers it; in Othello-GPT a linear probe fails on the absolute colours of the board while a two-layer probe succeeds, and a linear probe succeeds once the tiles are encoded relative to the player ([[li2023emergent]]; [[nanda2023emergent]]). Two linear probes for the same property can also have similar accuracy and fit directions with different causal effects: on LLaMA-2, mass-mean and logistic-regression truth probes have similar accuracy on held-out statements, but interventions along the directions they fit differ in their causal effect ([[marks2024geometry]]).
- **The causal effect.** An intervention has to be fixed: adding a multiple of a probe's direction to an activation ([[activation steering]]), removing its component ([[Directional ablation|directional ablation]]), replacing representations by the [[Least-squares concept erasure|LEACE]] map or another concept-erasure map, or patching one input's activation into another. For each intervention a solution would say at which layer and token position it acts, what quantity measures the effect on the output—an accuracy, a logit difference, a divergence between output distributions, a behavioural rate—and whether the effect is specific, leaving properties causally separable from the feature unchanged.
- **Naturally occurring inputs.** The inputs have to be fixed as a distribution, and the effect has to be measured on inputs drawn from it. Most causal evidence cited below is on constructed counterfactual word pairs, synthetic Othello board games, chess games played by humans, curated simple true/false statement templates, or targeted prompts; the Othello and chess papers say that whether their results generalize to natural language is left open ([[li2023emergent]]; [[karvonen2024emergent]]).
- **The conditions.** A solution would say how the effect depends on the model family and scale, the layer and position, the probe family and the data it was fitted on, the property or concept, and whether the property is encoded in one direction, in a low-dimensional subspace, or nonlinearly alongside other features.

## What is known

The results below fall into conditional theory, observations on natural-language models, interventions on controlled tasks, and related evidence from feature dictionaries. The cited papers state their own limits: Marks and Tegmark study only simple, uncontroversial statements and models in the LLaMA-2 family ([[marks2024geometry]]); the Othello and chess papers say that whether their results generalize to natural language is left open ([[li2023emergent]]; [[karvonen2024emergent]]).

### Conditional theory from a softmax language model

[[park2023linear]] formalizes a concept as a [[Concept variable|concept variable]] and a language model as a [[Softmax language model|softmax language model]], and proves what a linear direction in its token and context spaces implies for probing and intervention. The three results are conditional on the model having the softmax form and on the representation and causal-inner-product assumptions stated in their notes.

![[A concept direction acts as a linear probe]]

![[Adding a concept direction changes that concept only]]

![[A causal inner product unifies the two concept directions]]

The theory ties a probe direction to an intervention direction only after a [[causal inner product]] is chosen, and the paper's experiments are on LLaMA-2 7B with 27 concepts built from word pairs and translations ([[park2023linear]]). It does not state that a probe fitted to activations on natural text equals the causal direction, or that an arbitrary trained model has the directions the theorems assume.

### Probes and erasure on natural text

On ELMo, a linear probe reaches nearly the same part-of-speech accuracy as an MLP probe while being much more selective against a control task whose labels are random by word type; the control task exposes how much of an MLP probe's accuracy can come from memorization ([[hewitt2019designing]]).

![[A linear probe is selective on ELMo part-of-speech tagging]]

On BERT-base, amnesic probing removes the directions that linear classifiers use to read a property from the representation and measures the change in word prediction ([[elazar2021amnesic]]). Probe accuracy on six properties does not track the amnesic effect: removing dependency information changes word-prediction accuracy by 87.0 points, while removing phrase-boundary information leaves it nearly unchanged, and the two measures are reported uncorrelated.

![[Probe accuracy does not track what BERT uses in word prediction]]

Concept scrubbing with [[Least-squares concept erasure]] erases linearly available information about a concept from every transformer block and measures the change in language-model perplexity. Erasing coarse part-of-speech raises perplexity across the Pythia and LLaMA models tested, while erasing a random subspace of the same rank has little to no effect ([[belrose2023leace]]).

![[Erasing linearly available part-of-speech raises language-model perplexity]]

The erasure is an affine map that removes linear predictability, and the authors note that nonlinear encodings remain and call for narrower concepts and behavioural metrics ([[belrose2023leace]]).

The causal question has been tested directly for a truth probe on simple statements. In LLaMA-2 13B and 70B, shifting the hidden states of group (b), over the final token of the statement and end-of-sentence punctuation, along the direction of a linear truth probe changes the model's probability of `TRUE` versus `FALSE` on held-out statements from a different template dataset; mass-mean probe directions are more causally effective than logistic-regression and contrast-consistent search directions in 7 of 8 conditions despite similar classification accuracy ([[marks2024geometry]]).

![[Intervening along a truth probe direction changes a model's true/false judgments]]

The evaluation inputs are curated simple factual statements from a fixed template and topic, the intervention is applied to the localized hidden states, and the probe may also be trained on the nonfactual `likely` dataset ([[marks2024geometry]]).

Inference-time intervention fits a linear probe for truthfulness to each attention head, ranks the heads by probe accuracy, and shifts the top heads along a truth direction; in the paper's experiments this is the mass-mean shift, the difference between the mean truthful and false activations, unless specified otherwise. On TruthfulQA it raises the true*informative score of Alpaca from 32.5% to 65.1% ([[li2023inference]]).

![[Inference-time intervention raises the truthfulness of an instruction-tuned LLaMA]]

The paper says that it makes no claim about the mechanism by which the direction acts, and notes that the direction most correlated with truth might not be causal for truthful text generation ([[li2023inference]]).

Across 13 open chat models, refusal is mediated by a difference-in-means direction between the activations on harmful and on harmless instructions: removing the direction from the residual stream by directional ablation prevents refusal, and adding it induces refusal on harmless instructions ([[arditi2024refusal]]).

![[Refusal in chat models is mediated by a single direction]]

The direction is built from harmful and harmless instructions and is validated on held-out instructions of the same kind; the paper says its extraction is an existence proof, relies on heuristics, and leaves the meaning of the direction open ([[arditi2024refusal]]).

### Controlled and synthetic tasks

In Othello-GPT, a transformer trained only to predict the next move of Othello transcripts, the board state is linearly encoded when each tile is encoded relative to the player, and adding the probe directions to the residual stream changes the predicted moves to those legal in the edited board state ([[nanda2023emergent]]).

![[The board state of OthelloGPT is linearly encoded relative to the player]]

The earlier nonlinear probe on the same model recovers the absolute colours of the tiles, while a linear probe on those colours does not, and gradient-based editing of the activations through the nonlinear probe also moves the predicted moves towards those legal in the edited state ([[li2023emergent]]).

![[A nonlinear probe recovers the board state of Othello-GPT]]

![[Editing the probed board state changes the moves Othello-GPT predicts]]

The linear board probe is not a faithful account of the whole circuit: in late games the model's next-move prediction is correct at an earlier layer than the layer at which the linear probe recovers the board, although an intervention on the board state still changes the predicted moves ([[nanda2023emergent]]).

![[Othello-GPT sometimes predicts legal moves before it computes the board state]]

In GPT models trained on human chess games, linear probes recover the piece on each square and subtracting a probed piece direction from the residual stream makes the model play moves legal on the board with that piece removed ([[karvonen2024emergent]]). A linear probe also classifies the players' skill, and adding or subtracting a skill vector from contrastive activations raises or lowers the model's win rate ([[karvonen2024emergent]]).

![[A chess-playing language model linearly encodes the board state]]

![[A chess model's playing strength follows a skill vector in its activations]]

Both the Othello and chess results are on rule-based board games, and the Othello and chess papers state that they do not show the same for natural language ([[li2023emergent]]; [[karvonen2024emergent]]).

### Feature dictionaries and limits of interventions

The same distinction between reading a feature and the model using it appears for [[Sparse autoencoders|sparse-autoencoder]] features, which are directions of an overcomplete dictionary rather than directions of a linear probe fitted to a property. In Claude 3 Sonnet, clamping a feature of a sparse autoencoder to a high or low value changes the model's output in a way consistent with the feature's interpretation ([[templeton2024scaling]]).

![[Sparse autoencoder features steer the model they were trained on]]

For features of a Gemma 2 9B autoencoder, a correlational fuzzing score and an intervention score that asks how well an interpretation predicts the effect of intervening on the feature are slightly negatively correlated, so features with low correlational scores can be better explained by their downstream effects ([[paulo2024automatically]]).

![[Correlational interpretation scores miss what a feature causes]]

An intervention is also not by itself evidence that the direction of intervention is the feature the model uses. In a three-unit linear network, patching the hidden activation along a direction built from a causally disconnected and a dormant unit moves the output as much as patching along the unit that carries the signal ([[makelov2023subspace]]).

![[Patching along a subspace can move a model's output through a direction the data never excites]]

The same paper reports a one-dimensional subspace of the layer-8 MLP of GPT-2 small whose activation patch flips the name-position signal, although patching the whole MLP layer changes it in the opposite direction and most of the effect disappears when the part of the subspace in the kernel of the layer's output matrix is removed ([[makelov2023subspace]]).

![[Subspace activation patching finds a name-position direction in an MLP layer that does not carry it]]

## What a solution would have to show

- **A fixed definition of feature, intervention and effect.** It should name whether the feature is the property a probe decodes or the direction the probe fits, fix the intervention, the layer and token position, and the measure of change in the output on a stated distribution of naturally occurring inputs. It should not let the probe be chosen to make the intervention look causal.
- **Selectivity and a control.** It should show that the intervention changes the output on the target feature, and compare the effect on unrelated properties and behaviour with that of random directions, unrelated probes, or shuffled labels. On the evidence cited here, an effect can be produced by an intervention on a direction the model does not use, as the subspace-patching example shows ([[makelov2023subspace]]).
- **A relation between probe accuracy and causal effect.** Since two linear probes for the same property with similar accuracy can have different causal effects on the output, as mass-mean and logistic-regression truth probes do ([[marks2024geometry]]), a solution has to say which direction follows from the probe's training data and objective, or give the condition under which any probe that separates the property gives a causal direction. It also has to say how a property encoded nonlinearly or in more than one direction is treated ([[li2023emergent]]; [[nanda2023emergent]]).
- **Inputs drawn from the natural distribution.** It should test the intervention on held-out naturally occurring inputs, after fitting the probe and choosing the layer and strength on separate data, and report separate effects on different subsets of those inputs. The results above test curated statement templates ([[marks2024geometry]]), labelled question-answer pairs ([[li2023inference]]), harmful and harmless instructions ([[arditi2024refusal]]), synthetic Othello board games ([[li2023emergent]]; [[nanda2023emergent]]), or chess games played by humans ([[karvonen2024emergent]]).
- **Conditions on the model and the feature.** It should state how the effect depends on model family and scale, layer, probe method, property, and the number of co-active features. The theoretical statements of [[park2023linear]] assume a softmax language model and concepts with counterfactual pairs along a common direction; the empirical statements on natural text are on ELMo ([[hewitt2019designing]]), BERT ([[elazar2021amnesic]]), Pythia and LLaMA ([[belrose2023leace]]), LLaMA-2 and LLaMA-family instruction-tuned models ([[marks2024geometry]]; [[li2023inference]]), and 13 open chat models from five model families ([[arditi2024refusal]]).
- **An account of erasure and its collateral damage.** Linear erasure removes every direction a linear classifier uses, not one probe direction, and leaves nonlinear encodings; the studies on natural text report average word-prediction or perplexity changes, and the concept-scrubbing paper calls for narrower concepts and behavioural metrics ([[elazar2021amnesic]]; [[belrose2023leace]]).

## Approaches tried

- **Conditional theory of linear representation.** [[park2023linear]] formalizes concepts and a softmax language model, proves that an unembedding concept direction is the direction of a linear probe on the counterfactual pair and that adding an embedding concept direction changes that concept and leaves causally separable concepts unchanged, and defines a causal inner product that maps one direction to the other. It reaches the direction that an ideal probe and intervention should share under the model's assumptions; it does not say that a probe fitted to the activations of a trained transformer on natural inputs has that direction, and its experiments use counterfactual word pairs and translations on LLaMA-2 7B.
- **Control tasks and selectivity.** [[hewitt2019designing]] trains probes on control tasks whose labels are random by word type and defines selectivity as the difference between linguistic and control accuracy. It went as far as showing that an MLP probe on ELMo memorizes a control task while a linear probe is much more selective, and that selectivity can reverse the comparison of two layers; it measures what the probe can memorize, not whether the model uses the property.
- **Amnesic probing and iterative nullspace projection.** [[elazar2021amnesic]] removes linearly decodable directions for a property from BERT's representation, projects them out with iterative nullspace projection, and measures the change in word prediction against a control that removes random directions. It went as far as finding that the amnesic effect differs widely across properties and does not correlate with probe accuracy; it stops at linear removal in one model, with a different number of directions for different properties, and with some unrelated information removed.
- **Concept erasure and scrubbing.** [[belrose2023leace]] derives Least-squares concept erasure, a closed-form affine map that removes linearly available concept information with minimal expected squared edit, and applies it at every layer of Pythia and LLaMA models. It went as far as showing that erasing coarse part-of-speech raises perplexity while erasing a random subspace has little effect; the guarantee is only against linear predictors, the measure is average perplexity rather than a behavioural task, and the authors call for narrower concepts and behavioural metrics.
- **Interventions along probe and mean-difference directions.** [[marks2024geometry]] shifts hidden states along truth-probe directions and measures normalized indirect effects on `TRUE`/`FALSE` probabilities for LLaMA-2 13B and 70B, finding mass-mean directions more causal than logistic-regression or contrast-consistent search directions of similar accuracy on curated simple statements. [[li2023inference]] uses linear probes to rank attention heads and shifts the top heads along the mass-mean truth direction on TruthfulQA, raising the true*informative score of Alpaca, and says it makes no claim about the mechanism, noting that the direction most correlated with truth might not be causal for truthful text generation. [[arditi2024refusal]] extracts a difference-in-means refusal direction from harmful and harmless instructions in 13 open-source chat models, removes it by directional ablation and adds it back, changing refusal on held-out instructions while leaving most benchmark scores within confidence intervals; the meaning of the direction and the optimal way to extract it are left open.
- **Interventions on board games.** [[li2023emergent]] trains Othello-GPT on synthetic Othello transcripts, recovers the board with a nonlinear probe, and edits activations by gradient descent on the probe's class score to change the predicted moves; [[nanda2023emergent]] recovers the board with a linear probe when tiles are encoded relative to the player and changes the predicted moves by adding the probe directions, while reporting that in late games the moves are predicted before the board; [[karvonen2024emergent]] repeats the linear probing and intervention on chess games played by humans and also finds a skill direction whose addition or subtraction changes win rate. The setting is rule-based board games, and [[li2023emergent]] and [[karvonen2024emergent]] say the results do not establish the same for natural language.
- **Feature dictionaries and causal attribution.** [[templeton2024scaling]] trains sparse autoencoders on the middle-layer residual stream of Claude 3 Sonnet and shows that clamping a feature changes the output consistently with its interpretation; [[paulo2024automatically]] defines an intervention score for interpretations of sparse-autoencoder features and finds it slightly negatively correlated with a correlational fuzzing score; [[marks2024sparse]] builds sparse feature circuits whose nodes are sparse-autoencoder features and reconstruction error terms and measures their indirect effects on model behaviour. These methods intervene on dictionary features or circuit nodes rather than on the direction of a linear probe fitted to a property, and their results are stated for the autoencoders, models and tasks they study.
- **Subspace activation patching and interpretability illusions.** [[makelov2023subspace]] shows in a three-unit linear network and in GPT-2 small that patching along a subspace can move the output through a direction that is causally disconnected or dormant in the component, so that an intervention having an effect does not show that the patched direction is the feature the model uses. It identifies a failure mode of subspace interventions and proposes additional tests; it does not bound the causal effect of linear probe directions on natural inputs.
