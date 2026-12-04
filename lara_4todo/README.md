# lara_4todo

 Version: 0.9.1

 date    : 2026/12/03

 update :

***

laravel Rust , TODO SQLite Example

* SQLite DB
* Linux

***
* Test-code

* register
```
curl -X POST localhost:3000/auth/user_register \
 -H 'content-type: application/json' \
 -d '{"email":"a@example.com","password":"password123"}'
```

***
* login
```
curl -X POST localhost:3000/auth/user_login -H 'content-type: application/json' \
 -d '{"email":"a@example.com","password":"password123"}'
```

***
* add
```
curl -X POST localhost:8000/api/api_todo_add \
 -H 'content-type: application/json' \
 -d '{"title":"tit_4","content":"c4"}'
```
***
* select

```
curl -X POST localhost:8000/api/api_todo_select \
 -H 'content-type: application/json' \
 -d '{}'
```
***
* delete
```
curl -X POST localhost:8000/api/api_todo_delete \
 -H 'content-type: application/json' \
 -d '{"id": 2}'
```

***