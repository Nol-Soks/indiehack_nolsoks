Dual-Tiered Solana Staking Router (CPI Architecture)

🐽 Project Summary

Project is about helping people to get the task done which they might be pro-crastinating . User can create a goal and stake token ( for now it has been hardcoded to native SOL token ).
There are 2 options , RISKFREE and RISKY , if the user wants to put a goal but dont want to risk the tokens , he/she can select risk_free option where there is only time penalty.
If the user fails to complete the task , then the staked tokens are locked for some time as punishment . If the user wants to take some risk and is serious about any task , they can select risky tier and the some percentage of the staked token will be charged as a penalty .

Now coming to the verification part , there are a few approaches to it . 
First one is community based ,  I can add another feature where other users can also bet on anyone's task (whether he/she will complete it or not). Now the same people will act as the jury as well , and if 51% of the people agree that the task is completed , then the task will be treated as completed.
Second we can have admin based verification , where the admins personaally check where the task was actually completed or not.
Third is training a LLM model which can detect based on picture/video evidences .

Another feature i would like to append is reward system . We can reward users with custom tokens , later which might be redeemed into something else .

<img width="778" height="289" alt="image" src="https://github.com/user-attachments/assets/65121aff-0d9f-4f1e-9909-cbaef4f5e6dc" />

Project Structure
<img width="882" height="203" alt="image" src="https://github.com/user-attachments/assets/ad31cafe-4e85-420b-b93f-e7101093f083" />

🐽 A Note to the Reviewer :)  

I would like to apologize for the incomplete state of the testing infrastructure. 
The entire three-contract CPI architecture is successfully built, deployed, and the frontend client can correctly initiate the staking transaction (the route_create_goal function), including complex WSOL preparation and PDA derivations.
However, having received this comprehensive task only 10 days ago, there was insufficient time to implement the full automated test suite for the resolve_goal and claim_principal instructions, or to build out the corresponding resolution UI in the frontend. 
The successful deployment and functional client routing demonstrate the architectural capability of the solution within the given time constraints.

Overall its a conceptual idea for now , but will surely work on it  :)
