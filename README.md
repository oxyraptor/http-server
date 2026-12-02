ok so building http server is harder than i thought 

and error handeling is hard too

but we are getting there step by step 

right now we have succefully read the incomming request and split that request in individual string or path method header version 

and serializaion of methods that send raw http bytes over tcp 

to send over tcp we are using buff read and buff reader

this help us to get a vaild serizlized http response 
