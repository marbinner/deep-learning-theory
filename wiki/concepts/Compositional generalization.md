---
type: concept
summary: "Combining known parts in new ways, and where transformers fail at it."
home: "[[Scale and emergence]]"
prerequisites: []
frameworks: []
models: []
architectures: ["[[Transformers]]", "[[Recurrent networks]]"]
explains: []
status: partial
review: draft
---

> [!claim]
> Sequence-to-sequence networks and transformer language models fit the examples they are trained on and fail on examples that put the same parts into new combinations: on SCAN the best recurrent network reaches 99.8 per cent on a random split and 1.2 per cent when one primitive command must be used in constructions never seen with it, and on CFQ three encoder-decoder architectures fall from above 97 per cent on a random split to below 20 per cent on splits whose combinations of parts are held out.

**Compositional generalization** is the ability of a learner to handle test examples that combine parts it saw in training in other combinations. It is the property that the systematicity debate is about: a person who understands "run twice" and "sing" understands "sing twice", and the claim of Fodor and his co-authors was that an associative network cannot do the same. The question matters for deep learning because a network that fits its training set but has no such ability must be shown every combination it will meet, which [[lake2018generalization]] suggests may be one reason large models need so much data. The evidence the wiki holds is mostly not about natural language and not about the interiors of trained networks. It is about synthetic tasks with a known grammar or a known algorithm, where the set of combinations in the training data can be chosen, and there the gap between fitting and composing is large ([[lake2018generalization]]; [[keysers2020measuring]]).

```figure
id: same-parts-new-combinations
title: The same parts in training and in a combination held out for the test
about: A schematic of the split that tests the property, drawn from the article's Intuition section and [[Compositional generalization (definition)]]. The three dots at the bottom are the parts — words or rules — that all occur in training. Each pair of close dots in a box is a combination of two parts: the pair in the box on the left is one the training set held and the network is fit on, and the pair in the box on the right is a combination of the same parts held out for the test, absent from the training data, as in the "jump" split of SCAN.
frame: 0 .. 12 | 0 .. 5
box: (1.0, 2.2) (4.6, 4.4) | training combinations | grey
box: (7.4, 2.2) (11.0, 4.4) | held-out combinations | grey
dot: (4.5, 0.8) | | 
dot: (6.0, 0.8) | parts | below
dot: (7.5, 0.8) | | 
arrow: (4.5, 0.8) (3.05, 2.75) | seen in training | below
arrow: (7.5, 0.8) (8.95, 2.75) | held out | above
dot: (2.75, 2.55) | | 
dot: (3.05, 2.55) | | 
dot: (8.65, 2.55) | | 
dot: (8.95, 2.55) | | 
```

## Intuition

A compositional task is generated from parts. The commands of [[SCAN (dataset)]] are built from 13 words by a phrase-structure grammar, and the questions of [[CFQ (dataset)]] and their answers are built from 443 rules ([[lake2018generalization]], Section 2; [[keysers2020measuring]], Section 3, and Section 5.3 for the count of 443 rules); in both cases one can say exactly which parts an example contains and which combination of them it is. A *compositional* split holds the parts fixed — every word, every rule occurs in training — and holds out combinations of them. A model that has learned the rule that combines "twice" with a command applies it to any command; a model that has learned to map the surface of each training command to its answer has learned nothing that applies to a combination it has not seen, and its accuracy on the held-out combinations is the measure of which of the two it did.

The thought experiment that gives the split its name is due to Lake and Baroni ([[lake2018generalization]]). A person who has learned what the invented verb "dax" means, having learned "twice" and "and" with other verbs, understands "dax twice" and "sing and dax" at once. Their Experiment 3 is that experiment in a dataset: one primitive command, "jump", appears in training only as the bare word, while every modifier and conjunction appears with the other primitives. A systematic learner applies what it knows about "twice" to "jump" and succeeds; a learner that matches surface patterns has no training command that looks like "jump twice" and cannot apply what it learned about "twice" to it.

Two distributions are at work in such a split, and [[keysers2020measuring]] separate them. The distribution of the parts should be as alike as possible in training and test, so that a failure cannot be blamed on a part that the model never saw; the distribution of the combinations should be as different as possible, so that the test is hard. They measure the two with an atom divergence and a compound divergence, and build splits that keep the first below 0.02 and push the second as high as the data allows. The measure of the property, then, is the accuracy of a model on a split with a large compound divergence and a small atom divergence, and not its accuracy on a random split of the same data.

## The smallest model that shows it

The smallest setting in which the gap is visible is SCAN, because its grammar is tiny and its parts are words. The dataset has 20,910 commands, the grammar has no recursion, and the commands are never longer than 9 words ([[lake2018generalization]], Section 2). The baseline of the source is a random 80/20 split, on which the best of 180 sequence-to-sequence recurrent architectures reaches 99.8 per cent: the networks recombine the parts of a command, since the parts of every test command occur in training (Section 4, Experiment 1).

The "add jump" split then changes one thing. All commands that compose "jump" are removed from training, and the bare command "jump" is over-represented there, while the modifiers and conjunctions stay in training with "walk", "run" and "look". The best architecture reaches 1.2 per cent on the held-out commands and the architecture that is best on the whole suite reaches 0.08 per cent. The same split with "turn left" gives 90.3 per cent; the paper suggests that seeing action sequences containing `LTURN` is enough, probably because the model receives direct evidence about how that action is used in context, while the action that "jump" denotes occurs in training only in the answer to the bare command ([[lake2018generalization]], Section 4, Experiment 3). The paper's reading is that the network does not link "jump" to the other primitives: in the space of encoder states, the nearest neighbours of "jump" are far away and look arbitrary, where "run" sits near "walk" and "look".

The same contrast appears in CFQ, on a realistic scale. Three encoder-decoder architectures reach 97.4, 98.5 and 98.0 per cent on a random split of about 96 thousand training questions and 14.9, 17.9 and 18.9 per cent on the maximum-compound-divergence splits ([[keysers2020measuring]], Section 5.2, Table 4). The models are not undertrained: the same paper reports that the accuracy on a random split stays above 95 per cent even when the training set is ten times smaller.

## Formal statement

The property that both datasets test has a definition of its own, and it is relative to a split of one dataset ([[keysers2020measuring]], Section 1).

![[Compositional generalization (definition)]]

The first result is the experiment with the "dax" split of SCAN ([[lake2018generalization]], Section 4).

![[Sequence-to-sequence networks fail to compose a primitive seen only in isolation]]

The second is the same question on CFQ, where the compound divergence of the split is varied over its whole range ([[keysers2020measuring]], Section 5.2).

![[Accuracy on CFQ falls below 20 per cent on maximum-compound-divergence splits]]

The third is on tasks whose answer is computed by an algorithm rather than generated by a grammar, and on transformer language models rather than on networks trained from scratch ([[dziri2023faith]], Section 3.1).

![[Transformer accuracy on multi-step compositional tasks falls to zero as the problem grows]]

Emitting the steps of the computation does not by itself remove the failure: the fourth result is the same experiment with a scratchpad ([[dziri2023faith]], Section 3.1).

![[Scratchpad training does not make transformers generalize to deeper computation graphs]]

## Evidence and limits

In each of the three studies a model that is near-perfect in distribution reaches a small fraction of that accuracy when the combinations are held out ([[lake2018generalization]]; [[keysers2020measuring]]; [[dziri2023faith]]). On CFQ the compound divergence of the split is more strongly correlated with accuracy, with a squared correlation of 0.81 to 0.88 against 0.11 to 0.22 for the ratios of input and output lengths, which the paper reads as the stronger explanation, though it notes that an output-length split is harder still than its compound divergence would suggest ([[keysers2020measuring]], Section 5.2).

What the sources show about remedies is partial. Showing the network more composed commands helps: with 8, 16 and 32 composed "jump" commands in training, the accuracy on the rest rises to 38.3, 77.8 and 88.4 per cent, which the paper calls significant but still far from systematic ([[lake2018generalization]], Section 4). Teaching the model the intermediate steps does not remove the failure: GPT-3 fine-tuned on question-scratchpad pairs is near-perfect on the computation graphs it was trained on and fails on graphs that are deeper or wider, as it does without the scratchpad ([[dziri2023faith]], Section 3.1). Neither paper reports a method that restores the property in general.

What the sources do not show is any of the following. They do not give a theorem that a transformer or a recurrent network cannot generalize compositionally on a task of this kind: the accuracy figures are measurements on particular datasets, splits and models, and a different training distribution gives a different figure, as the 90.3 per cent of the "turn left" split shows ([[lake2018generalization]], Section 4). On natural language they show the same failure only in a proof-of-concept experiment with one invented adjective, translated correctly in 1 of 8 constructions, which the paper calls preliminary ([[lake2018generalization]], Section 4, Experiment 4). They do not locate the failure in the weights: the nearest neighbours of the encoder states in SCAN, and the frequency with which the subgraphs of a test instance's computation occur in training, describe what a model's answers correlate with, not the computation it performs ([[lake2018generalization]]; [[dziri2023faith]], Section 3.2.2). And the theoretical argument of [[dziri2023faith]], that errors compound exponentially over independent steps, assumes that the errors of the one-step estimator are independent and that recovery is bounded, which the paper states as an assumption rather than a property of trained models.

The scale of the benchmarks is a limit of another kind. CFQ is generated from a fixed set of rules, so its questions are those the rules produce ([[keysers2020measuring]], Section 3), and the models of the three studies go up to GPT-3, ChatGPT and GPT-4 of 2023 ([[dziri2023faith]], Section 3). The oldest of the three studies is on recurrent networks of 2018 ([[lake2018generalization]]), and no note in the wiki repeats its add-jump split on a transformer trained from scratch; the transformer result on SCAN in [[keysers2020measuring]] uses its own maximum-compound-divergence split.

## Relation to other ideas

**Length generalization** is the neighbouring property, and it is a different one. There the test inputs are longer than those in training and the parts and their combinations may be the same; here the lengths can be held fixed and the combinations changed. [[keysers2020measuring]] measure both on the same datasets and report that the compound divergence predicts the accuracy better than the length ratios do, which is why the two are separate pages rather than one. Both are measured on the same splits, and [[keysers2020measuring]] report that the compound divergence explains the accuracy better than the length ratios do.

**Chain of thought** enlarges what a fixed-depth transformer can compute: with one intermediate token per gate of a boolean circuit, a constant-depth decoder solves what the circuit solves ([[Chain of thought simulates circuits of its size]]). That bound is about the functions a transformer can compute with the right weights.

**Compositional functions** is the approximation-side counterpart. There the target is itself a composition of simple functions and the question is whether a deep network represents it with a number of parameters that does not grow exponentially with the dimension; the page holds the results the wiki has on that question. That question is about the function class a network can represent, and this page is about the distribution it is trained on, which is why the two are separate pages.

**What a fixed-depth transformer can represent at all** is a different bound, and it is not what fails on the tasks of this page. A hard-attention transformer cannot model 2Dyck, the language of well-nested brackets of two types, at any depth ([[A hard-attention transformer cannot model Parity or 2Dyck]]), and with soft attention it stays a constant above the best cross-entropy on that language as the input grows ([[A soft-attention transformer converges to chance on Parity and stays separated on 2Dyck]]). Those results are about languages and about transformers whose parameters are given, so they bound the functions a transformer can compute. [[dziri2023faith]] notes that every task it analyses belongs to a class that transformers express, and that its focus is error accumulation rather than the expressivity of the architecture (Section 6).

The **systematicity debate** is where the question comes from. Fodor and Pylyshyn argued that a network that associates inputs with outputs cannot have the property, and [[lake2018generalization]] introduces its dataset as the first study of modern sequence-to-sequence models against that argument; its conclusion is that the models succeed when the test commands are mixtures of constructions seen in training and fail when the test needs a rule applied to a new primitive. Whether the failure is a limit of the architecture or of maximum-likelihood training on input-output pairs is what the papers leave open: the partial remedy the experiments show is more composed examples, which raises accuracy but leaves the behaviour far from systematic, and the sources this page rests on show no training method that removes the need for them.
