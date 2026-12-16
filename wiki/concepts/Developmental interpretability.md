---
type: concept
summary: "Reading a trained network as the end point of a development: which structure formed during training, when it formed, and what it displaced."
home: "[[Interpretability]]"
prerequisites: []
frameworks: []
models: []
explains: []
status: open
review: draft
---

> [!claim]
> In the models where it has been measured, a structure that the trained network shows appears at a time of training rather than all at once: a generalizing circuit forms while the training and test losses are flat and the test loss drops only afterwards, induction heads form in the same narrow window in which the [[in-context learning score]] jumps, and a read-out that shows the structure a trained network uses can show none of it at an earlier checkpoint. What is absent from a read-out early is a property of that read-out: [[liu2022towards]] says that no choice of dimensionality reduction is guaranteed to find the structure, and that part of it is present at initialization. The readings below say that a structure formed at a time; none of them predicts when the next one will.

**Developmental interpretability** is the reading of a trained network as the end point of a development. The question it asks is not only what the weights compute but which structure formed during training, when it formed, and what it displaced. Its unit is the checkpoint: the same measurement — a progress measure, an attention head score, a read-out of the weights — taken at many points of one training run and compared across runs. It sits inside [[Circuits and mechanistic interpretability|mechanistic interpretability]], which reads a trained model, and inside the study of [[Grokking]] and of [[Abrupt transitions in training]], which read the run; developmental interpretability is where the two meet, the mechanism read off the weights at a time when the behaviour has not yet changed.

The measurements the wiki holds are for [[Transformers]] on language and arithmetic tasks; whether the same readings apply to other architectures is not recorded, and a note on the name of the reading is at the end of the page.

```figure
id: developmental-interpretability-checkpoints
title: Two checkpoints and what the read-out shows at each
about: A diagram of the reading the article describes, drawn from [[Structured representations predict generalisation on addition]]. Each box is one checkpoint of one training run, and the dots inside it are the first two principal components of the learned embeddings of [[liu2022towards]], drawn in the plane of those two components; the arrow between the boxes is training. The box labelled *before* shows what the paper's Figure 1 shows early in training, where neither a principal component analysis nor a t-SNE reveals any structure, and the paper adds that no choice of dimensionality reduction is guaranteed to find structure and that part of the structure required for generalization is present at initialization, so the picture is a read-out that shows nothing and not an absence. In the box labelled *after* the dots lie on a circle, which is the structure whose appearance the paper reads as the arrival of generalization. The dots are drawn, not measured: neither the ten symbols of the task nor their embeddings are to scale, and the diagram's numbers measure nothing.
frame: 0 .. 12 | 0 .. 6
box: (0.7, 0.9) (5.3, 4.5) | an earlier checkpoint | grey
dot: (1.9, 1.8) | | grey
dot: (3.5, 3.4) | | grey
arrow: (5.7, 2.7) (6.9, 2.7) | training
box: (7.3, 0.9) (11.9, 4.5) | a later checkpoint | grey
circle: (9.6, 2.7) | 1.3 | | second
dot: (8.3, 2.7) | | second
dot: (9.6, 4.0) | | second
dot: (10.9, 2.7) | | second
dot: (9.6, 1.4) | | second
text: (3.0, 5.35) | *before*
text: (9.6, 5.35) | *after*
```

## Intuition

The measurements the wiki holds start from runs in which the read-outs show no structure yet: the head scores show none before the window in which the heads form ([[olsson2022induction]]), the first two principal components of the embeddings show none early in training ([[liu2022towards]]), and during memorisation the frequencies the final model will use are unused ([[nanda2023progress]]). What is missing from a read-out is not necessarily missing from the model. [[liu2022towards]] say of the transformer they study that no choice of dimensionality reduction is guaranteed to find any structure, and that it is therefore challenging to show explicitly that generalization only occurs when a structure exists; they report that projecting the embeddings at initialization onto the principal axes at the end of training shows that some of the structure required for generalization exists before training, which they read as a connection with the [[Lottery ticket hypothesis]]. Training moves the weights along a path, and the path need not carry the read-outs of the final model until late. The measurements the wiki holds are of three kinds.

**A behaviour measure moves first, or last.** The in-context learning score of a decoder-only transformer is below $0.15$ nats, develops abruptly in a narrow early window, and is then roughly constant for the rest of training; the same window is where induction heads form ([[olsson2022induction]], Argument 1). In grokking the behaviour measure moves last: the excluded and restricted losses of [[nanda2023progress]] move while the train and test losses stay flat, and the test loss drops suddenly only in the cleanup phase, after the generalizing circuit has formed.

**A structure is absent before a checkpoint and present after.** In the transformer that [[liu2022towards]] study, the first two principal components of the embeddings show no structure early in training, and validation accuracy starts to increase as the two components form a circle. In the two-layer transformer of [[bietti2023birth]], the key-query matrices learn nothing until the output matrix of the second layer has learned the output associations, and only then do they learn to focus attention; the order of learning is top-down.

**A progress measure separates what the loss does not.** The excluded and restricted losses of [[nanda2023progress]] keep, respectively, the constant term and the twenty Fourier terms of the five key frequencies of the generalizing algorithm and everything except those terms; the restricted loss keeps what the algorithm needs and the excluded loss keeps what memorisation needs, and the two move in opposite directions during a stretch of training in which both the training and the test loss stay flat. A measure of degeneracy of the loss landscape divides a training run of a two-layer transformer into five stages, most of whose boundaries coincide with an interpretable change ([[hoogland2024loss]]).

## The smallest model that shows it

The smallest setting in the wiki with a development is the toy model on addition without modulo of [[liu2022towards]]: two learned embeddings per symbol, their sum, and a decoder with the addition operation hard-coded in it. The accuracy on the whole dataset is predicted from the parallelogram structure present in the embeddings: the fraction of the dataset in the set obtained by adding to the training pairs every pair that the parallelograms of the embeddings, and the relations they imply, derive. The paper checks the prediction over training-set ratios: in Figure 3 the predicted and the measured accuracy are plotted against the training fraction with one dot per random seed, in a toy setup with $p = 10$, one-dimensional embeddings and the addition hard-coded in the decoder, and the paper reports that they align well there. The $45$ training pairs and the $10$ held out for validation that the phase-diagram experiment of the paper's Section 4.1 uses are that of the experiment, not of the check: the source names no training-set size for Figure 3.

![[Structured representations predict generalisation on addition]]

A second layer is where the same question becomes about a composition of components, and the two-layer model of [[bietti2023birth]] is the smallest in which an order of learning can be read. Its input, output and positional embeddings, the value and output matrices of both layers and the query matrices — which are set to the identity, so that each key matrix serves as key and query — are frozen at random initialization; the two key matrices of the two layers, the output matrix of the second layer and a single linear feed-forward layer after the second attention block are trained, on a bigram task in which some transitions are sequence-specific. In the experiment of Figure 3, which removes the feed-forward layer, freezing each layer in turn until iteration $300$ and reading memory-recall probes shows that the output matrix of the second layer learns the correct output associations even when trained alone, but does not suffice for good accuracy; the key-query matrices learn nothing until it has, and after that they learn to focus attention on the relevant tokens, which recovers the induction-head behaviour and leads to near-perfect accuracy.

![[Key-query matrices learn to focus attention after the output matrix]]

The order is what this page reads from the probe: at initialization no matrix has the structure of the task, and at the end every matrix has one, but the probe says which one had to move first.

## Formal statement

The statements below are measurements on checkpoints: each names the models and the runs it was made on, and none of them is a theorem about training.

The first is the pattern that gave the subject its main testbed. A decoder-only transformer trained on a table of a binary operation fits its training set long before its validation accuracy leaves chance, which then rises suddenly toward perfect generalization.

![[Grokking of transformers on binary operation tasks]]

The order in which the parts of such a run change is measured by the progress measures of [[nanda2023progress]]: the generalizing circuit forms while the train and test losses stay flat, and the test loss drops suddenly only afterwards, in the cleanup phase, after the memorising components have been removed.

![[Grokking proceeds through memorisation, circuit formation and cleanup]]

The same order, on the side of the mechanism rather than of the behaviour: in decoder-only transformers trained on text, the heads that score as induction heads form in the window in which the in-context learning score jumps, and the one-layer model forms neither.

![[Induction heads form during the phase change of in-context learning]]

The structure a trained model ends with need not be visible in a read-out early: in the transformer of [[liu2022towards]] the first two principal components of the embeddings show no structure before the accuracy rises, and the circle appears with it.

![[Structured representations predict generalisation on addition]]

And the order can be read by freezing parts of the model: in the two-layer model of [[bietti2023birth]] the output matrix learns the output associations before the key-query matrices learn to focus attention.

![[Key-query matrices learn to focus attention after the output matrix]]

The five stages of [[hoogland2024loss]] put the same question on the loss landscape: plateaus of the estimated local learning coefficient divide the training run of a two-layer attention-only transformer into stages, and most boundaries coincide with an interpretable change — bigram statistics, frequent $n$-grams and the positional embedding, then the previous-token and induction heads.

![[Degeneracy plateaus divide transformer training into stages]]

## Evidence and limits

The wiki has no figure that plots a structure against the time of training, so the page shows none.

What the measurements have in common is that each is an observation on a few runs, and each source says what it does not show.

- **The co-occurrence is correlational.** [[olsson2022induction]] present the agreement of the score jump and of the induction-head formation as their first of six arguments and say that it is only an observation that the two co-vary; the causal evidence they have — the head ablations — exists only for the small models.
- **The measures are defined for the model they were made on.** The excluded and restricted losses of [[nanda2023progress]] separate the generalizing from the memorising components of a one-layer transformer on modular addition; the paper says its metrics are specific to small networks on one particular algorithmic task and that it lacks a general notion of criticality to predict when the transition happens. It reports the same three phases for four other seeds, with the dividers between the phases differing by seed, and it attributes circuit formation to weight decay on the evidence that the sum of squared weights falls with it.
- **The stage division is one model on one dataset.** [[hoogland2024loss]] show similar divisions on independent runs, do not claim that the list of developments is exhaustive, find no significant change in the last stage, and leave the connection between the singular learning process and stagewise development open.
- **The structures are read off checkpoints of small models.** The toy model of [[liu2022towards]] has one-dimensional embeddings for the agreement between predicted and measured accuracy, and the paper says the index is too restrictive in higher dimensions; the two-layer model of [[bietti2023birth]] freezes most of its matrices and trains on synthetic bigram data, and the paper leaves the finite-dimension and finite-sample regime to future work and says that more elaborate models — learned embeddings, factorized key-query and value matrices, non-linear feed-forward layers — are needed for more complex tasks such as language modeling.
- **Nothing predicts the time.** [[Grokking]] records that none of its sources predicts the onset time from the task, the architecture and the hyperparameters, and [[nanda2023progress]] says it lacks a general notion of criticality for the transition. The developmental readings say that a structure formed at a time; they do not say when the next one will.

> [!note] The name of this reading
> The page is planned on the [[Interpretability]] hub as "the study of how structure forms during training, through phase transitions of the loss landscape". None of the sources uses that wording. [[olsson2022induction]] call the window in which induction heads form the *phase change* and compare it to ice melting; [[nanda2023progress]] call their measures *progress measures*; [[hoogland2024loss]] call the stages their measure reveals *developmental stages* and read them from singular learning theory, and have a section called "Towards developmental interpretability" on what degeneracy shows. The compound name is the hub's, and no source gives it the sense the page gives it; the page says what the measurements are.

## Relation to other ideas

- **[[Circuits and mechanistic interpretability]]** reads the weights of a trained model; developmental interpretability reads the same weights along the path that produced them. The induction-head account is the clearest case: the mechanism is defined at the end of training, and its formation is an observation on the run.
- **[[Grokking]]** and [[Abrupt transitions in training]] are the phenomena whose timing this page measures; [[Phase transitions in learning]] gives the physics vocabulary in which some of the accounts are stated.
- **[[Training dynamics of attention]]** is the same question for one component: its note records that the attention weights of a head start uniform and become concentrated in the trained model — [[tian2023scan]] prove the movement for the one-layer transformer of its Assumption 1 on next-token prediction, and [[zhai2023stabilizing]] report that across the architectures and tasks they try, low attention entropy is accompanied by high training instability, that no entropy collapse was observed in language-model training, and that a causal relation between the two is unclear.
- **[[Local learning coefficient]]** is the measure whose plateaus divide the run of [[hoogland2024loss]] into stages; the wiki notes there that no result bounds a network's generalization error by it.
- **[[Feature splitting and absorption]]** is the developmental question on the side of the dictionary: a feature of a larger sparse autoencoder splits into finer ones, which is a statement about what the features of one model become in another rather than about what a model's weights become during its training.
- **[[Open problems]]** collects what is unknown: [[Origin of abrupt capability transitions]] asks when and why a capability appears suddenly, which is the question the timings on this page leave open.
