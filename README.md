ok so building http server is harder than i thought 

and error handeling is hard too

but we are getting there step by step 

right now we have succefully read the incomming request and split that request in individual string or path method header version 

and serializaion of methods that send raw http bytes over tcp 

to send over tcp we are using buff read and buff reader

this help us to get a vaild serizlized http response 

implemented routing that maps http methods pairs to httpresponse add 500 Internal Server error and optionally 405 Method not allowed to httpstatus 

we implemethed this method so that no single client error crashes the whole server


today i learn abt multi threading and understand nothing though docs helped a lot but ill spend next few days learning abt it 

anyway toady i used AI for the first time in this journey to understand code and its implementation and im not sure how should i use AI in learning like i strictly command gemini not to give me the code snippet but insted gimme the ways to implenet it and docs to take reference and also some repos on how other ppl have implement that methods

i will be experimenting eith AI in learning and maybe use it development for some bigger projects 

the project is finished 
ik it does not have an UI or TUI of somekind but tbh it doesnt need one 

this project is for understanding how http methods / servers works 

so what i learnt so far??
how to listen to incomming http request and build a tcp listner
how to parse through that http request
decode the raw http text
how to respond to the incomming http request over tcp and serving files
robust error handeling(IMP)
multithreading(still figuring out)
and shutdown

thats what we learned so far

if im being honest i used AI to manage all the bugs 
like manual fixing the bugs was to time consuming AI helps a lot actually

so that the end of this project.