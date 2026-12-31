import { useNavigate } from "@tanstack/react-router";
import { Plus } from "lucide-react";
import { useState } from "react";

import { api, required } from "../api/client";
import { change } from "../copy/sync";
import { useTexts } from "../texts";
import { Dialog } from "../ui/dialog";
import { Field } from "../ui/field";
import { Form, text } from "../ui/form";

export function CreateProject() {
  const { common, projects: texts } = useTexts();
  const [open, setOpen] = useState(false);
  const navigate = useNavigate();

  async function create(values: FormData) {
    const body = { name: text(values, "name") };
    const { id } = await required(change(api.POST("/projects", { body })));
    setOpen(false);
    await navigate({ to: "/projects/$id", params: { id } });
  }

  return (
    <>
      <button
        type="button"
        onClick={() => setOpen(true)}
        className="flex w-full items-center gap-2.5 rounded-xl px-2 py-1.5 pointer-coarse:py-3 font-semibold text-soft hover:bg-hover"
      >
        <Plus size={18} />
        {texts.create}
      </button>
      <Dialog open={open} onClose={() => setOpen(false)} title={texts.create}>
        <Form submit={create} label={common.save}>
          <Field label={texts.name} name="name" required />
        </Form>
      </Dialog>
    </>
  );
}
