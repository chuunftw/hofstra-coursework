#include <Arduino.h>
#include "mylib.h"

void mylib_function(){
    Serial.println("hello function");
}
void MyLibClass::mylib_method(){
    Serial.println("hello method");
}