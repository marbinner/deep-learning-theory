---
type: concept
summary: "Reverse-engineering the algorithms inside trained networks, as an empirical source of facts for theory."
home: "[[Feature learning]]"
prerequisites: ["[[Transformers]]", "[[Attention mechanism]]"]
frameworks: []
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> Several behaviours of small transformers have been reverse-engineered into circuits — sets of components with identifiable roles — and the accounts are checked by ablations and knockouts, not by inspection alone.

**Mechanistic interpretability** is the project of reverse-engineering the computation that a trained network performs: not only which function it approximates on a distribution, but which internal parts compute which intermediate quantities, and how those parts are connected. A **circuit** is the unit of that account, a subgraph of the model's computational graph that is responsible for one behaviour. [[wang2023interpretability]] describe the project as explaining the behaviour of a model in terms of its internal components, and call their own account of a natural language task in GPT-2 small, to their knowledge, the largest end-to-end attempt at reverse-engineering such a behaviour. The page is about how circuits are found, how an account is tested, and what the accounts give a theory of deep learning.

## Intuition

A forward pass can be drawn as a computational graph. Its nodes are the terms of the pass — a token embedding, an attention head, a position-wise network, a token position — and its edges are the interactions between them: a residual connection, a projection that a later component reads, an attention pattern that moves information between tokens. [[wang2023interpretability]] draw GPT-2 small this way and treat a circuit as a subgraph of it.

In a transformer the graph is unusually concrete, because every layer reads the residual stream, computes, and adds its result back. A head of one layer therefore writes into a space that a head of a later layer can read, and the pair can implement an algorithm that neither implements alone; [[olsson2022induction]] study the case in which this composition produces an induction head. The residual stream is the sum of the outputs of all earlier layers and the embedding, so each layer's contribution is one term of that sum.

A circuit explanation is a causal claim, and it is tested as one. If the named components are the ones the model uses, knocking them out should remove the behaviour, and knocking out the components outside the circuit should leave it. [[wang2023interpretability]] turn this into three criteria: **faithfulness**, that the circuit performs the task about as well as the whole model; **completeness**, that it still matches the whole model after parts of it are removed; and **minimality**, that each of its parts is needed. The account of indirect object identification is the one in the wiki that applies all three.

## The smallest model that shows it

A one-layer transformer trained on modular addition is a model small enough that every component can be examined, and its circuit has been understood end to end. The behaviour is a classification task on pairs of residues, and the algorithm it learns can be stated in a sentence: it represents each residue by sines and cosines at a few frequencies and adds them with trigonometric identities, so that addition becomes rotation on a circle. [[nanda2023progress]] establish the algorithm with four kinds of evidence — periodic weights and activations, a neuron-to-logit map that is a sum of sines and cosines with trigonometric identities read off the MLP neurons, a degree-two polynomial approximation of the heads and neurons, and ablations in the Fourier basis — and the account is checked component by component rather than inferred from the task.

![[Fourier multiplication algorithm for modular addition]]

The same model gives a circuit tied to training dynamics. [[nanda2023progress]] define two losses that separate the generalizing components of the logits from the memorising ones and measure them on checkpoints, and the measures divide training into a phase in which the network memorises, a phase in which the circuit forms while the test loss is flat, and a phase in which the memorising components are removed and test accuracy rises.

![[Grokking proceeds through memorisation, circuit formation and cleanup]]

[[nanda2023progress]] find that the formation of the circuit depends on how the model is trained. In this setting the generalizing circuit does not form within the training budget without weight decay or another regularizer, and the amount of data changes whether the model groks at all.

![[Regularisation and limited data for grokking in one-layer transformers]]

A second layer is where composition appears. A later head can read what an earlier one wrote, and the pair can implement an algorithm that neither head implements alone. The case that [[olsson2022induction]] study is the induction head: a first head copies information about the previous token, and a second head uses it to attend to the token that followed an earlier occurrence of the present token, so the pair predicts that the present token will be followed by what followed it before.

![[Induction head]]

[[olsson2022induction]] find that the heads form abruptly in a narrow window early in training, in the same window in which a measure of in-context learning jumps and the training loss shows a bump.

![[Induction heads form during the phase change of in-context learning]]

The mechanism is not a curiosity of two-layer models. [[olsson2022induction]] measure induction heads in decoder-only transformers up to 13 billion parameters, and remove them in the small models to see what they do. The ablation is the clearest evidence in the wiki that a named component carries a named behaviour.

![[Removing induction heads removes most in-context learning of small models]]

## Formal statement

The definition below is [[wang2023interpretability]]'s. A circuit is defined by its place in the computational graph and by the function that knocking out the rest of the model leaves it with. The definition fixes the nodes as the terms of the forward pass and leaves their granularity open, and the two granularities in use differ: features in the vision work that the paper cites, and model components in the accounts of transformers on this page.

![[Circuit]]

The account of a behaviour is checked by intervention rather than by inspection. [[wang2023interpretability]] define the function of a circuit by mean ablation: every node outside the circuit is replaced by its average activation over a reference distribution, and the circuit is credited with what the modified model still does. Faithfulness compares the circuit's performance with the whole model's, completeness asks whether the circuit keeps matching the whole model after its own parts are removed, and minimality asks whether each part is needed. Their account of indirect object identification in GPT-2 small is the test of these criteria that the wiki records in most detail.

![[A circuit of 26 attention heads implements indirect object identification in GPT-2 small]]

## Evidence and limits

The evidence for a circuit is a combination of three kinds. An intervention can show that a component is used, as with the path patching of [[wang2023interpretability]] and the head ablations of [[olsson2022induction]]. A progress measure can show that the circuit is formed at a particular time in training, as with the restricted and excluded losses of [[nanda2023progress]]. And the weights can be projected or expanded to show what each component computes, as with the Fourier analysis of the same paper.

![[Automated circuit discovery recovers the IOI circuit better than baselines]]

The discovery of a circuit has also been partly automated. [[conmy2023towards]] systematize the workflow — choose a behaviour, a dataset and a metric; choose a granularity and so a computational graph; prune edges with patching until the circuit is as small as it can be — and automate the last step. Their ACDC recovers hand-found circuits better than two baselines on three of five tasks, and the paper reports where it fails.


- **Size.** The accounts are of small models. [[wang2023interpretability]] study GPT-2 small, with 12 layers and 12 heads per layer, and report only a preliminary analysis of GPT-2 medium; [[olsson2022induction]] find the clearest ablation evidence in small attention-only models and have no head ablations for their full-scale models.
- **Coverage.** [[wang2023interpretability]] intervene on attention heads only, and leave the role of MLPs, layer normalization and the embedding matrices open; knocking out all MLPs after the first layer stops the model from doing the task.
- **Completeness.** Their circuit is faithful and passes the minimality test, but a greedy search finds sets of its nodes for which the circuit and the whole model still differ, after the knockout, by 87% of the original logit difference, so the account is not complete under the strongest criterion.
- **Uniqueness.** A circuit is one description of a computation. [[nanda2023progress]] find the same kind of algorithm across seeds, primes and depths, and the key frequencies differ between runs, so the account is of the same kind across runs while its detail differs.
- **Ground truth.** The circuits that [[conmy2023towards]] use to score automated discovery are those reported by earlier authors, and the paper says that they are likely to contain extraneous edges and to miss important ones, so the score is measured against an account that is itself not exact.
- **Method.** The circuits are found by hand, with interventions chosen by the researchers, or with ACDC, whose threshold is chosen by them. [[conmy2023towards]] report that ACDC is not robust and fails at some settings.

## Relation to other ideas

**Features and superposition.** The nodes of a circuit can be features, directions in activation space, rather than whole components. [[Superposition]] is the phenomenon in which a network represents more features than it has dimensions, so the features are not orthogonal and a feature need not be a single neuron. [[elhage2022superposition]] define it as a linear representation that represents more features than dimensions, and [[cunningham2023sparse]] learn directions in the residual stream of a language model with sparse autoencoders and find them more interpretable than the neuron basis.

![[Sparse autoencoders recover more interpretable features than the neuron basis]]

**The linear representation hypothesis.** The claim that high-level concepts are represented linearly as directions in a representation space is stated for language models by [[park2023linear]]. See [[Linear representation hypothesis]].

**Subnetworks.** A circuit is not the same as a sparse subnetwork that trains to full accuracy, the subject of the [[Lottery ticket hypothesis]]. A lottery ticket is a subnetwork that, trained in isolation from its original initialization, reaches test accuracy comparable to the dense network's ([[frankle2019lottery]]); a circuit is a subgraph of an already trained model, selected to explain a behaviour.

**Theory.** The accounts of [[olsson2022induction]] and [[nanda2023progress]] each tie a named algorithm to a measurable change in a trained model. [[nanda2023progress]] observe that the progress measures rise relatively smoothly before the phase transition and do not predict when it will happen, and call for theory and practice that would predict the timing of such changes.

