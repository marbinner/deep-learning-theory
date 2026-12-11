---
type: paper
title: "Gymnasium: A Standard Interface for Reinforcement Learning Environments"
authors: [Mark Towers, Ariel Kwiatkowski, Jordan Terry, John U. Balis, Gianluca De Cola, Tristan Deleu, Manuel Goulão, Andreas Kallinteris, Markus Krimmel, Arjun KG, Rodrigo Perez-Vicente, Andrea Pierré, Sander Schulhoff, Jun Jet Tai, Hannah Tan, Omar G. Younis]
year: 2024
venue: "arXiv preprint (published in Advances in Neural Information Processing Systems 38 (NeurIPS 2025), Datasets and Benchmarks Track, DOI 10.52202/085713-4916)"
arxiv: "2407.17032"
summary: "Introduces Gymnasium, the standard environment interface: one `Env` abstraction with `observation_space`, `action_space`, `reset` and `step`, and a catalogue of well-tested environments and a benchmark against them."
review: draft
---

## What it shows

- Gymnasium gives every environment one interface, the `Env`, whose attributes `observation_space` and `action_space` and whose methods `reset` and `step` define it; an `Env` roughly corresponds to a partially observable Markov decision process, with some notable differences (Sections 3 and 4).
- The library ships a collection of well-tested environments fully compliant with the API that can serve as references for new implementations or as simple testing grounds for algorithm development: classic control (Cartpole, Acrobot, Mountain Car, Pendulum), toy text, Box2D and MuJoCo, plus a maintained list of external environments (Section 3.1).
- Classic control environments are simple physics simulations with continuous observation spaces and either discrete or continuous actions; they serve as quick and simple evaluations of new algorithm implementations because of their simplistic reward structures and small observation and action spaces, with Mountain Car the exception that is often hard to solve without a deliberate exploration mechanism due to its sparse rewards (Section 3.1).
- A benchmark of popular algorithms' performance against these environments is provided by Huang et al. (2024), with training curves and benchmarks from several training libraries (Section 3.1).

## Limits

- The paper describes the environments and their general uses but gives no per-environment specification: no reward formula, no termination rule and no reset range for any single environment.
- The paper is a software and benchmark paper; it states no result about learning algorithms themselves.