import { invoke, isTauri } from '@tauri-apps/api/core'
import { todayKey } from './tasks'
export type Project = {id:string;name:string;description:string;archived:boolean}
export type Goal = {id:string;title:string;projectId:string|null;targetAt:string|null}
export type Milestone = {id:string;goalId:string;title:string;completed:boolean;dueAt:string|null}
export type CalendarEvent = {id:string;title:string;eventDate:string;startTime:string;endTime:string;projectId:string|null;details:string}
export type Planner = {projects:Project[];goals:Goal[];milestones:Milestone[];events:CalendarEvent[]}
export const emptyPlanner:Planner={projects:[],goals:[],milestones:[],events:[]}
export async function listPlanner():Promise<Planner>{return isTauri()?invoke('list_planner'):emptyPlanner}
async function write(command:string,args:Record<string,unknown>){if(!isTauri())throw Error('Open the native app to save data.');await invoke(command,args)}
export const saveProject=(project:Project)=>write('save_project',{project})
export const saveGoal=(goal:Goal)=>write('save_goal',{goal})
export const saveMilestone=(milestone:Milestone)=>write('save_milestone',{milestone})
export const saveEvent=(event:CalendarEvent)=>write('save_event',{event})
export const deleteGoal=(id:string)=>write('delete_goal',{id})
export const deleteMilestone=(id:string)=>write('delete_milestone',{id})
export const deleteEvent=(id:string)=>write('delete_event',{id})
export const percent=(done:number,total:number)=>total?Math.round(done/total*100):0
export const fromDay=(day:string)=>new Date(day+'T12:00:00')
export function shiftDay(day:string,offset:number){const d=fromDay(day);d.setDate(d.getDate()+offset);return todayKey(d)}
export function calendarDays(day:string,week:boolean){
  const d=fromDay(day);if(!week)d.setDate(1);d.setDate(d.getDate()-d.getDay())
  const start=todayKey(d);return Array.from({length:week?7:42},(_,i)=>shiftDay(start,i))
}
export function shiftMonth(day:string,offset:number){const d=fromDay(day);d.setDate(1);d.setMonth(d.getMonth()+offset);return todayKey(d)}
export const newProject=():Project=>({id:crypto.randomUUID(),name:'',description:'',archived:false})
export const newGoal=():Goal=>({id:crypto.randomUUID(),title:'',projectId:null,targetAt:null})
export const newMilestone=(goalId:string):Milestone=>({id:crypto.randomUUID(),goalId,title:'',completed:false,dueAt:null})
export const newEvent=(eventDate:string):CalendarEvent=>({id:crypto.randomUUID(),title:'',eventDate,startTime:'09:00',endTime:'10:00',projectId:null,details:''})
