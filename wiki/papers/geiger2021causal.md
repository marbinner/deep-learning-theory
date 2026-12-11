---
type: paper
title: "Causal Abstractions of Neural Networks"
authors: ["Atticus Geiger", "Hanson Lu", "Thomas Icard", "Christopher Potts"]
year: 2021
venue: "NeurIPS 2021"
arxiv: "2106.02997"
summary: Proposes causal abstraction analysis of neural networks, in which a high-level causal model is aligned with neural representations and interchange interventions test whether the network has the model's causal structure.
review: draft
---

## What it shows

The paper turns the theory of causal abstraction of Beckers and Halpern (2019) into a method for analysing a trained network. The method has three stages: state a high-level causal model that might explain the behaviour, search for an alignment between its variables and locations in the network, and test the alignment with **interchange interventions**, which replace the representation at a location for a base input with the representation the network creates for a source input. The high-level model is a constructive abstraction of the network under the alignment when, for every pair of inputs and every intervention on a high-level variable, the intervened network and the intervened high-level model produce the same output.

The paper works the method through on a network that adds three integers, and then on neural natural language inference models trained on the Multiply Quantified NLI (MQNLI) dataset, whose labels come from a tree-structured natural logic model. It reports that a fine-tuned BERT model realizes the natural logic causal model on subsets of the examples, and that a bidirectional LSTM baseline does not. It also argues that probing cannot establish causal role, with an analytic example of a network in which a representation encodes information that has no effect on the output.

## Limits

The abstraction relation is checked on a sample of inputs and holds exactly only on subsets of them; the paper reports the largest such subset as a clique size, not a claim about all inputs. The alignments are searched over a hand-restricted set of locations, so a failure to find one is not evidence that no alignment exists. The case study is one dataset and two model families.
