- If a recipe is sent to creation or update and one of it's ingredients does not exist, we roll back. Creating the ingredients would be overcomplicated in some scenarios such as that the ingredient is another recipe.


TODO:
- update and delete must be id based. Otherwise it will not be possible to e.g. modify the name. IncomingRecipe does not have an id, so it must be replaced. It may be neccessary to create a version of IncomingRecipe that does have an id.
- At the moment, update and delete are not atomic because they are doing operations in different tables in different transactions. Different actions must be implemented in the repository following the tx (transaction) patron, that first does the actions and commits them at the end of the process. (See Create)