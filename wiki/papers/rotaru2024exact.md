---
type: paper
title: "Exact worst-case convergence rates of gradient descent: a complete analysis for all constant stepsizes over nonconvex and convex functions"
authors: [Teodor Rotaru, François Glineur, Panagiotis Patrinos]
year: 2024
arxiv: "2406.17506"
summary: Derives the exact worst-case rate of gradient descent with a constant step size on smooth functions with an upper and a lower curvature bound, covering the convex, strongly convex and weakly convex cases.
review: draft
---

## What it shows

- For every constant step size below two over the upper curvature bound, the paper gives the exact worst-case bound on the squared gradient norm of the iterates, as a function of the step size, the two curvature bounds and the number of steps, and it constructs a worst-case function that attains it.
- The bounds cover the convex case (Theorem 2.2), the strongly convex case (Theorem 2.3) and the weakly convex case (Theorem 2.4), and the standard smooth non-convex bound appears as the case with no lower curvature bound.
- The optimal constant step size depends on the number of steps, and for strongly convex functions it tends to two over the sum of the two curvature bounds, which gives a linear rate (Proposition 2.14).
- A step size sequence that is computed once and does not depend on the number of steps beats every constant step size in the worst case, at a linear rate for strongly convex functions (Theorem 2.18).

## Limits

- The bounds are worst-case over the whole class of functions with the two curvature bounds; the paper says nothing about which functions neural network objectives belong to.
- The rates are for a constant step size in the range below two over the upper curvature bound, the range in which a step of the descent lemma decreases the objective. The paper's dynamic schedule reaches above it.
- The worst-case functions are one- to three-dimensional and are built to attain the bound; they are not models of trained networks.
