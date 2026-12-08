---
type: result
summary: With equally important and equally sparse features, the fraction of a dimension each feature occupies clusters at 1/2, 2/3, 3/4, 2/5 and 3/8, the values associated with antipodal pairs and regular polytopes.
rigor: empirical
provenance: published
source: "[[elhage2022superposition]]"
locator: "The Geometry of Superposition, Uniform Superposition"
assumes: ["[[Sparse independent features]]"]
uses: ["[[Feature dimensionality]]"]
about: ["[[Superposition]]"]
review: draft
---

Consider the ReLU output model with uniformly important and uniformly sparse features, $N \gg m$. As the sparsity varies, the [[Feature dimensionality|dimensionality]] of the features does not vary continuously. It clusters at a few values: $1/2$, corresponding to an antipodal pair that puts two features in one dimension; $2/3$, corresponding to an equilateral triangle; $3/4$, corresponding to a tetrahedron; $2/5$, corresponding to a pentagon; and $3/8$, corresponding to a square antiprism. Features that are not learned have dimensionality $0$.

The paper reports this for $N = 400$ features and $m = 30$ dimensions. It says that the number of input features does not matter as long as it is much larger than the number of dimensions, and that doubling the number of dimensions doubles the number of features the model learns, leaving the fractions unchanged.

## Method

The paper trains ReLU output models at a range of sparsity levels with all features equally important and equally sparse. For each trained model it computes the dimensionality of every feature from the embedding matrix, plots the values against sparsity, and annotates the clusters with the corresponding feature geometries.

## Remarks

The paper says that these fractions are the values expected when features are embedded as the vertices of uniform polytopes, and that non-uniform configurations appear as combinations of smaller uniform ones. It calls the geometric story unusually specific to the toy model and uncertain to generalize.
